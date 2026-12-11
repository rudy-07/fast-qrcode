# fast-qrcode

A drop-in, Rust-accelerated QR code generator for Python built with PyO3, `miniz_oxide`, and `rayon`.

Pure-Python QR libraries spend most of their time in nested loops: Galois field polynomial division, 8-pass mask penalty scoring over 2D boolean lists, and per-module image or XML construction. `fast-qrcode` moves the entire ISO/IEC 18004 pipeline into native Rust while keeping API compatibility with `qrcode` and producing bit-exact matrices and pixel-exact 1-bit PNGs.

## Highlights

- **132x to 666x faster** Reed-Solomon error correction (`GF(2^8)` lookup tables + LFSR encoder).
- **160x to 1,066x faster** data encoding, chunk optimization, and block interleaving.
- **35x to 51x faster** matrix placement and zero-clone 8-mask penalty evaluation.
- **29x to 48x faster** end-to-end SVG, 1-bit PNG, and ASCII rendering via direct Rust APIs (`8.3x to 25x` through the drop-in `QRCode` class).
- **Up to 108x faster** batch generation (`34,000+ SVGs/sec` and `13,500+ PNGs/sec` on 12 logical CPUs) by releasing the Python GIL and parallelizing across cores with `rayon`.
- **83% to 97% lower** peak Python heap allocation (`tracemalloc`).
- **Bit-exact parity** with upstream `qrcode` 8.2 across all 40 versions and all error correction levels (`L`, `M`, `Q`, `H`).

## Architecture

```mermaid
flowchart LR
    Py["Python Caller\n(QRCode / make / make_batch_*)"] -->|"PyO3 (GIL released)"| Enc["encoder.rs\nChunking & BitBuffer"]
    Enc --> RS["reed_solomon.rs\nGF(2^8) LFSR"]
    RS --> Mat["matrix.rs\nFlat Module Grid"]
    Mat --> Mask["mask.rs\nZero-Clone 8-Mask Scoring"]
    Mask --> SVG["render.rs: SVG\nMerged &lt;path&gt;"]
    Mask --> PNG["render.rs: PNG\n1-bit + miniz_oxide"]
    Mask --> ASCII["render.rs: ASCII\nUnicode Half-Blocks"]
    SVG --> Out["Python bytes / str"]
    PNG --> Out
    ASCII --> Out
```

## Installation

```bash
pip install fast-qrcode-py
```

### From source (requires Rust and Python 3.9+)

```bash
git clone https://github.com/rudy-07/fast-qrcode.git
cd fast-qrcode
python -m venv .venv
# Linux/macOS: source .venv/bin/activate
# Windows PowerShell: .\.venv\Scripts\Activate.ps1

pip install maturin
maturin develop --release
```

## Usage

### Drop-in `qrcode` replacement

```python
import fast_qrcode as qrcode

qr = qrcode.QRCode(
    version=None,
    error_correction=qrcode.ERROR_CORRECT_M,
    box_size=10,
    border=4,
)
qr.add_data("https://github.com/rudy-07/fast-qrcode")
qr.make(fit=True)

# Save 1-bit PNG directly (no Pillow required)
qr.make_image().save("qr.png")

# Print to terminal
qr.print_ascii()
```

Or using the top-level helper:

```python
import fast_qrcode

img = fast_qrcode.make("https://github.com/rudy-07/fast-qrcode")
img.save("qr.png")
```

### Direct native API (lowest overhead)

When you want raw `bytes` or `str` without instantiating a `QRCode` wrapper:

```python
import fast_qrcode

png_bytes = fast_qrcode.make_png(b"https://example.com", error_correction=fast_qrcode.ERROR_CORRECT_L)
svg_bytes = fast_qrcode.make_svg(b"https://example.com", error_correction=fast_qrcode.ERROR_CORRECT_L)
ascii_str = fast_qrcode.make_ascii(b"https://example.com", error_correction=fast_qrcode.ERROR_CORRECT_L)
```

### Multi-core batch generation (`rayon`)

For bulk workloads, `make_batch_png` and `make_batch_svg` release the GIL and process all payloads in parallel across CPU cores:

```python
import fast_qrcode

urls = [f"https://example.com/item/{i:05d}".encode() for i in range(500)]
pngs = fast_qrcode.make_batch_png(urls, error_correction=fast_qrcode.ERROR_CORRECT_L)
svgs = fast_qrcode.make_batch_svg(urls, error_correction=fast_qrcode.ERROR_CORRECT_L)
```

## Benchmarks

All benchmarks were measured on Windows with Python 3.11.9, `qrcode` 8.2, `Pillow` 13.0.0, Rust 1.98.1 (`--release`), and PyO3 0.23 on a 12-logical-CPU machine. Raw JSON data is stored in `results/`.

### Component-by-Component Speedups

![Component-by-Component Speedups](results/charts/01_component_speedups.png)

### End-to-End Latency Comparison

![End-to-End Latency Comparison](results/charts/02_end_to_end_latency.png)

| Workload | `qrcode` Mean (us) | `fast_qrcode.QRCode` (us) | Direct Native (us) | Speedup (Class / Direct) |
| :--- | ---: | ---: | ---: | ---: |
| `matrix/short_url_L` (v2, 25B) | 3,191.0 | 156.3 | 155.6 | 20.4x / 20.5x |
| `svg/short_url_L` (v2, 25B) | 4,941.8 | 225.8 | 123.6 | 21.9x / 40.0x |
| `png/short_url_L` (v2, 25B) | 3,897.6 | 470.5 | 139.4 | 8.3x / 28.0x |
| `matrix/medium_json_M` (v11, 219B) | 30,047.7 | 1,370.0 | 1,358.6 | 21.9x / 22.1x |
| `svg/medium_json_M` (v11, 219B) | 45,698.7 | 2,091.7 | 1,312.3 | 21.8x / 34.8x |
| `png/medium_json_M` (v11, 219B) | 37,818.8 | 2,245.2 | 1,091.8 | 16.8x / 34.6x |
| `matrix/max_byte_v40_L` (v40, 2953B) | 157,399.2 | 6,357.8 | 5,615.5 | 24.8x / 28.0x |
| `svg/max_byte_v40_L` (v40, 2953B) | 231,295.0 | 9,249.3 | 4,737.7 | 25.0x / 48.8x |
| `png/max_byte_v40_L` (v40, 2953B) | 181,469.6 | 9,330.9 | 4,879.7 | 19.4x / 37.2x |

### Throughput and Multi-Core Batch Scaling

In pure Python, running `qrcode` across 12 threads is slower than running sequentially (1,743 ms vs 1,587 ms for 500 matrices) because of GIL contention. Releasing the GIL in Rust turns the same workload into 14.7 ms for 500 SVGs (34,086 QR/s) and 37.0 ms for 500 PNGs (13,514 QR/s).

![Throughput and Multi-Core Batch Scaling](results/charts/03_throughput_and_batch_scaling.png)

### Python Heap Memory Usage

![Python Heap Peak Allocation](results/charts/04_python_memory_reduction.png)

## Reproducing Tests and Benchmarks

```bash
pip install "qrcode[pil]" pytest pytest-benchmark psutil maturin matplotlib
maturin develop --release

# Run Rust unit tests + Python parity suite (37 tests total)
cargo test --lib
pytest tests/

# Run full benchmark suite and regenerate charts
python benches/bench_baseline.py
python benches/bench_final.py
python benches/plot_results.py
```

## Project Layout

```text
fast-qrcode/
├── Cargo.toml
├── pyproject.toml
├── LICENSE
├── CONTRIBUTING.md
├── CHANGELOG.md
├── src/
│   ├── lib.rs                  # PyO3 module bindings + rayon batch endpoints
│   └── core/
│       ├── gf256.rs            # GF(2^8) lookup tables (0x11D)
│       ├── reed_solomon.rs     # Generator polynomial + LFSR encoder
│       ├── tables.rs           # ISO 18004 RS block & alignment tables
│       ├── encoder.rs          # Optimal chunking, bit-packing, interleaving
│       ├── matrix.rs           # Matrix construction + BCH format/version info
│       ├── mask.rs             # Zero-clone 8-mask N1-N4 penalty scoring
│       └── render.rs           # Merged-path SVG, 1-bit PNG, Unicode ASCII
├── python/fast_qrcode/
│   ├── __init__.py             # Drop-in QRCode wrapper + make()
│   └── __init__.pyi            # PEP 484 type stubs
├── tests/                      # Rust-vs-Python parity & API tests
├── benches/                    # Reproducible benchmark & plotting scripts
└── results/                    # Baseline/final JSON metrics + PNG charts
```

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.
