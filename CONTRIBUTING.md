# Contributing

Open an issue with the Windows version, app version, CPU/GPU/NPU model, selected items, and steps to reproduce. Remove identifying information from logs before posting.

Use Rust stable and the Visual Studio C++ build tools/Windows SDK. Run:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo build --release --locked --bin glint-compact
```

Tests cover all 256 item selections, configuration persistence, layout and text bounds, tray pixels, and adapter LUID parsing. They do not replace checking hardware readings against a known workload on a real PC.

For GUI inspection, `cargo run --bin glint-compact -- --inspect-ui` adds a standard frame. Normal launches remain title-bar-free. The `sample` binary prints adapter/counter wiring for diagnostics; `traypreview` emits synthetic rendered examples.

The inherited specs and `UPSTREAM-README.md` describe the upstream design. `README.md`, this changelog and the current code describe the compact fork.
