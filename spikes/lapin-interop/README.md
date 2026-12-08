# Lapin / HyrxMQ interoperability spike

This crate is deliberately outside the compositor Cargo workspace. It isolates the AMQP client and its async runtime so that no Lapin executor or dependency is pulled into Smithay/calloop while compatibility is being established.

## Requirements

- Rust 1.89.0 (same pin as `rust/rust-toolchain.toml`)
- HyrxMQ exposing its AMQP 0-9-1 adapter
- An AMQP URI in `AMQP_ADDR` for live tests

Lapin is pinned to 4.13.0. The crate has mutually exclusive runtime feature selections:

- `runtime-tokio` (default): Lapin's Tokio integration
- `runtime-smol`: Lapin's smol integration

Both use Lapin's runtime abstraction. The Tokio profile owns a runtime with `async_rs::Runtime::tokio()`; Lapin's `default_runtime()` maps to `tokio_current()` and therefore requires an already-entered Tokio runtime. The smol profile uses Lapin's `default_runtime()` global smol executor. Both profiles compile under Rust 1.89.0 in [CI run 758](https://github.com/zharia/orrery-window-manager/actions/runs/48000964914).

## Compile both configurations

```sh
cargo check --manifest-path spikes/lapin-interop/Cargo.toml --no-default-features --features runtime-tokio
cargo check --manifest-path spikes/lapin-interop/Cargo.toml --no-default-features --features runtime-smol
```

## Live broker round trip

Run the binary against a disposable HyrxMQ instance:

```sh
AMQP_ADDR='amqp://user:password@127.0.0.1:5672/%2f' \
  cargo run --manifest-path spikes/lapin-interop/Cargo.toml --no-default-features --features runtime-tokio
```

The probe declares an exclusive auto-delete queue, applies prefetch 1, enables publisher confirms, publishes one message with `correlation_id` and `reply_to`, consumes it, validates the body and correlation ID, acknowledges the delivery and closes the connection.

This proves only the AMQP primitives exercised against the broker. It does not yet test the ORRERY spatial request schema, Hyrx authorization, reconnect recovery, cancellation under load, queue saturation or Node interoperability. The same broker probe must be run with `runtime-smol` before comparing runtime behaviour.

## Acceptance gates

1. **Complete:** both runtime configurations compile under Rust 1.89.0; see [CI run 758](https://github.com/zharia/orrery-window-manager/actions/runs/48000964914).
2. **Complete:** both runtime profiles complete the live HyrxMQ AMQP round trip in [live interop run 6](https://github.com/zharia/orrery-window-manager/actions/runs/48002163181): Tokio and smol each received publisher `Ack(None)`, consumed the published body, validated `correlation_id` and `reply_to`, and acknowledged the delivery.
3. **Complete:** HyrxMQ's Node `amqplib` interop gate passes against the same live broker in [live interop run 8](https://github.com/zharia/orrery-window-manager/actions/runs/48002504770): ten messages were published with confirms, consumed and body-verified, and a mandatory unroutable publish produced `basic.return` (reply code 312). This and the Lapin gate establish independent Node/Rust client interoperability with HyrxMQ, not yet the ORRERY spatial request/reply schema across languages.
4. QoS/prefetch, confirms, ack/nack, bounded admission and broker restart behaviour are measured.
5. Broker I/O is confined to a dedicated service thread; compositor dispatch/frame paths never await it.
6. The production runtime choice is justified by measured idle/loaded resource use, tail latency, shutdown and recovery behaviour.

No Lapin dependency is added to `rust/compositor` by this spike.

### Protocol codec MSRV pin

Lapin 4.13.0 was released against `amq-protocol` 10.7.0, but its compatible dependency range also permits later 10.x releases. The first CI resolution selected 10.9.0 and its protocol subcrates, which require Rust 1.91. The spike therefore pins `amq-protocol = 10.7.0` directly to constrain Cargo's shared dependency resolution to the release Lapin 4.13.0 was tested with. This preserves the repository's Rust 1.89 baseline without pretending Lapin's own declared MSRV guarantees the MSRV of an unconstrained transitive graph.


## CI evidence and source-level corrections

The first compile run exposed two source-level API issues after the dependency graph had resolved: `Connection::close` requires a `ShortString` reason, and the correlation-ID accessor returns an owned `Option<ShortString>` which must be borrowed for comparison. Both were corrected. [CI run 758](https://github.com/zharia/orrery-window-manager/actions/runs/48000964914) passed the Tokio and smol compile profiles, as well as the repository TypeScript and Rust compositor jobs. No live broker connection was made by that workflow.


### Runtime-context finding

The first live attempt reached the HyrxMQ TCP listener but panicked before opening an AMQP connection: Lapin's Tokio `default_runtime()` returns `async_rs::Runtime::tokio_current()`, which borrows an ambient Tokio runtime rather than creating one. The standalone probe had none. The Tokio profile now explicitly constructs an owned runtime with `async_rs::Runtime::tokio()`; within its `block_on` context, Lapin's internal default-runtime lookup can safely bind to that current runtime. This is a probe lifecycle correction, not evidence of a broker incompatibility.


## Live HyrxMQ evidence

[Live interop run 6](https://github.com/zharia/orrery-window-manager/actions/runs/48002163181) passed against HyrxMQ commit `1bceeaaddbcfead1af130266b3783dc3ff01691e`. The workflow built and launched the actual HyrxMQ AMQP listener, then ran both Lapin runtime profiles against it. Each profile received publisher confirmation `Ack(None)`, consumed the message, verified the exact body plus `correlation_id` and `reply_to`, acknowledged the delivery, and closed the connection. This proves the tested AMQP primitives with this pinned broker revision; it does not prove restart recovery, queue saturation, throughput or compositor integration.

The workflow has since been extended to run HyrxMQ's own Node `amqplib` interop gate against the same broker process. That cross-client gate is separate evidence and must pass before declaring Node/Rust interoperability. The Rust and Node tests currently exercise equivalent AMQP mechanics, but they do not yet exchange the ORRERY versioned spatial-index request/response contract with one another.


### Node amqplib gate passed

[Live interop run 8](https://github.com/zharia/orrery-window-manager/actions/runs/48002504770) ran the HyrxMQ repository's `scripts/interop/node_interop.js` against the same listener process used by the two Lapin probes. Node `amqplib` completed the handshake, declared a direct exchange and exclusive queue, bound and consumed it, published ten messages with publisher confirms, verified all ten bodies, acknowledged deliveries, and received `basic.return` for a mandatory unroutable publish (reply code 312). The complete workflow passed.

This now establishes that both Rust Lapin runtime profiles and Node `amqplib` independently interoperate with the pinned HyrxMQ broker. It does not yet establish that the Node spatial-index request envelope is accepted by Rust's typed admission API and answered with a correlated response. That remains the next contract-level integration test.
