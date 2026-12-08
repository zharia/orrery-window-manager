# Lapin / HyrxMQ interoperability spike

This crate is deliberately outside the compositor Cargo workspace. It isolates the AMQP client and its async runtime so that no Lapin executor or dependency is pulled into Smithay/calloop while compatibility is being established.

## Requirements

- Rust 1.89.0 (same pin as `rust/rust-toolchain.toml`)
- HyrxMQ exposing its AMQP 0-9-1 adapter
- An AMQP URI in `AMQP_ADDR` for live tests

Lapin is pinned to 4.13.0. The crate has mutually exclusive runtime feature selections:

- `runtime-tokio` (default): Lapin's Tokio integration
- `runtime-smol`: Lapin's smol integration

Both use Lapin's `default_runtime()` abstraction. Both profiles compile under Rust 1.89.0 in [CI run 758](https://github.com/zharia/orrery-window-manager/actions/runs/48000964914). This is compile-time compatibility evidence only; no runtime is selected for production by this experiment alone.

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
2. Both complete the same live HyrxMQ round trip.
3. Node `amqplib` and Rust Lapin exchange the same versioned request and correlated response.
4. QoS/prefetch, confirms, ack/nack, bounded admission and broker restart behaviour are measured.
5. Broker I/O is confined to a dedicated service thread; compositor dispatch/frame paths never await it.
6. The production runtime choice is justified by measured idle/loaded resource use, tail latency, shutdown and recovery behaviour.

No Lapin dependency is added to `rust/compositor` by this spike.

### Protocol codec MSRV pin

Lapin 4.13.0 was released against `amq-protocol` 10.7.0, but its compatible dependency range also permits later 10.x releases. The first CI resolution selected 10.9.0 and its protocol subcrates, which require Rust 1.91. The spike therefore pins `amq-protocol = 10.7.0` directly to constrain Cargo's shared dependency resolution to the release Lapin 4.13.0 was tested with. This preserves the repository's Rust 1.89 baseline without pretending Lapin's own declared MSRV guarantees the MSRV of an unconstrained transitive graph.


## CI evidence and source-level corrections

The first compile run exposed two source-level API issues after the dependency graph had resolved: `Connection::close` requires a `ShortString` reason, and the correlation-ID accessor returns an owned `Option<ShortString>` which must be borrowed for comparison. Both were corrected. [CI run 758](https://github.com/zharia/orrery-window-manager/actions/runs/48000964914) passed the Tokio and smol compile profiles, as well as the repository TypeScript and Rust compositor jobs. No live broker connection was made by that workflow.
