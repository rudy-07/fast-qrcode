# Contributing to fast-qrcode

Contributions, bug reports, and benchmark improvements are welcome.

## Development Setup

Prerequisites:
- Rust toolchain (`rustc` / `cargo`)
- Python 3.9 or newer
- `maturin`

Create a virtual environment, install development dependencies, and build the release extension:

```bash
python -m venv .venv
# Linux/macOS: source .venv/bin/activate
# Windows PowerShell: .\.venv\Scripts\Activate.ps1

pip install "qrcode[pil]" pytest pytest-benchmark psutil maturin matplotlib
maturin develop --release
```

## Running Tests

Run both the Rust unit tests and the Python parity suite before submitting changes:

```bash
cargo test --lib
pytest tests/
```

All QR outputs must remain bit-exact with upstream `qrcode` (verified via matrix parity tests and pixel-exact PNG checks).

## Running Benchmarks

Always benchmark against a `--release` build (`maturin develop --release`), never a debug build.

```bash
python benches/bench_baseline.py
python benches/bench_final.py
python benches/plot_results.py
```

## Code Guidelines

- Keep `src/core/` free of `pyo3` dependencies so the core library stays testable with `cargo test`.
- Release the GIL (`py.allow_threads`) on any PyO3 entrypoint that performs encoding, matrix construction, or rendering.
- Keep public Python signatures and type stubs in `python/fast_qrcode/__init__.pyi` in sync with `src/lib.rs`.
