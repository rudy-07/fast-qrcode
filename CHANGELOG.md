# Changelog

All notable changes to `fast-qrcode` will be documented in this file.

## [0.1.0] - 2026-12-11

### Added
- `GF(2^8)` lookup tables (`0x11D` primitive polynomial) and LFSR Reed-Solomon encoder (`rs_encode`, `rs_encode_batch`).
- ISO/IEC 18004 data encoder supporting Numeric, Alphanumeric, and Byte modes with automatic chunk optimization, version fitting (1 to 40), and RS block interleaving (`create_data`).
- Flat-memory QR matrix builder and zero-clone 8-mask N1-N4 penalty evaluator (`make_matrix`, `make_matrix_flat`).
- Native renderers for merged-path SVG (`make_svg`), 1-bit grayscale PNG via `miniz_oxide` (`make_png`), and half-block Unicode ASCII (`make_ascii`).
- Multi-core `rayon` batch generation (`make_batch_png`, `make_batch_svg`) with GIL release.
- Drop-in `QRCode` class, `make()` helper, and PEP 484 type stubs (`__init__.pyi`).
- Parity test suite (34 Python tests + 3 Rust unit tests) and reproducible benchmark scripts with chart generation.
