# Contracts

Versioned domain and cross-process contracts. Define command/event/snapshot envelopes, identifiers, errors, protocol versions and shared schemas. Contract changes require compatibility tests on both Rust and TypeScript sides. Do not place database-specific query types here.

The seed currently defines only a versioned outer envelope. It does not yet encode the complete ontology or payload schemas. Add command-specific validation, stable error codes and compatibility fixtures in S002-01/S002-02.
