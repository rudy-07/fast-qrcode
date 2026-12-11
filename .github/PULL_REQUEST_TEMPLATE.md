## Summary
Describe the changes in this pull request and link any related issues.

## Checklist
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo test --lib` passes
- [ ] `pytest tests/` passes (bit-exact parity verified)
- [ ] Updated `python/fast_qrcode/__init__.pyi` if public Python APIs changed
- [ ] Re-ran benchmarks with `--release` if performance-sensitive code changed
