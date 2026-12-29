### fix(ci): clear the release-gate clippy errors and dependency advisories

- Removed the two no-op `.clone()` calls in `settings_render.rs` and `workspace/render.rs` that clippy rejects on copy references.
- Upgraded `zbus` to 5.19.1 and 6.9.0 (RUSTSEC-2026-0724) and `rquickjs` to 0.15.0 (RUSTSEC-2026-0709); the plugin host drains promise jobs through `Ctx::drain_jobs`, which replaces the removed `Runtime::execute_pending_job` loop.
