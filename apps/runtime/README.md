# Information Environment Runtime

Node.js LTS / TypeScript composition root. It wires domain packages, protocol, lifecycle and observability, and exclusively owns database connections.

The current entrypoint demonstrates only deterministic start/stop. It does not create Contexts, invoke the Dev Container CLI, enforce isolation, persist domain state or provide IPC.
