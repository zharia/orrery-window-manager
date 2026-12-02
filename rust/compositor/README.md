# Native Wayland Compositor

Rust / Smithay native execution subsystem. Owns Wayland protocol, surfaces, input, focus, outputs, frame scheduling and presentation, plus basic fallback window policy.

Must remain usable without Node.js or the database. Must not absorb ontology, semantic graph, transformation, session persistence or strategic navigation responsibilities. No blocking IPC in frame/input paths.
