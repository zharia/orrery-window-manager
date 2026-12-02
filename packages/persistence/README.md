# Persistence

Repository ports, storage adapters, migrations, persistence coordinator, ordered mutation queue, coalescing, journal, checkpoints and recovery. Node runtime is the sole database owner. Keep vendor SDKs behind adapters. Ordinary persistence must not block compositor or UI interaction.
