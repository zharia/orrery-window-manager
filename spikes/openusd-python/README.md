# OpenUSD Python API spike

This directory is an isolated evaluation harness, not a production runtime or a decision to embed Python in ORRERY.

It exercises the official OpenUSD Python bindings against the v26.11 release line (the v26.11.1 source release) to validate stage metadata, layer composition, stable-ID lookup, runtime window projection and persistence boundaries. The `usd-core` wheel contains the core USD libraries; it does not include Hydra or the optional imaging stack.

The production binding/process decision remains open. The results must be compared with a native C++ service process and Rust FFI before selecting the deployment model.

## Run

Requires CPython 3.12 and a compatible Linux x86-64 wheel:

```sh
python -m venv .venv
. .venv/bin/activate
python -m pip install --only-binary=:all: -r spikes/openusd-python/requirements.txt
python -m unittest discover -s spikes/openusd-python -p 'test_*.py' -v
```

The spike uses temporary directories and does not write scene data into the repository.
