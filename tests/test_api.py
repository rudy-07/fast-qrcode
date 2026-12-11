"""End-to-end API tests for drop-in `fast_qrcode.QRCode`, `make()`, and `rayon` batching."""

from __future__ import annotations

import hashlib
import io
import json
from pathlib import Path

import fast_qrcode
import qrcode
from PIL import Image
from qrcode.image.svg import SvgPathImage


def test_dropin_qrcode_class_parity() -> None:
    payload = "https://example.com/qr/12"
    py_qr = qrcode.QRCode(error_correction=qrcode.constants.ERROR_CORRECT_L, box_size=10, border=4)
    py_qr.add_data(payload)
    py_qr.make(fit=True)

    rs_qr = fast_qrcode.QRCode(error_correction=fast_qrcode.ERROR_CORRECT_L, box_size=10, border=4)
    rs_qr.add_data(payload)
    rs_qr.make(fit=True)

    assert rs_qr.version == py_qr.version
    assert rs_qr.get_matrix() == py_qr.get_matrix()

    py_buf = io.StringIO()
    rs_buf = io.StringIO()
    py_qr.print_ascii(out=py_buf)
    rs_qr.print_ascii(out=rs_buf)
    assert rs_buf.getvalue() == py_buf.getvalue()

    png_buf = io.BytesIO()
    rs_qr.make_image().save(png_buf)
    img = Image.open(io.BytesIO(png_buf.getvalue()))
    assert img.size == (330, 330)

    svg_bytes = rs_qr.make_image(image_factory=SvgPathImage).to_string()
    assert svg_bytes.startswith(b"<svg ")


def test_baseline_fingerprints_match() -> None:
    baseline = json.loads(Path("results/baseline.json").read_text(encoding="utf-8"))
    fps = baseline["fingerprints"]
    payloads = {
        "short_url_L": ("https://example.com/qr/12", fast_qrcode.ERROR_CORRECT_L),
        "short_url_H": ("https://example.com/qr/12", fast_qrcode.ERROR_CORRECT_H),
        "numeric_100_M": ("1" * 100, fast_qrcode.ERROR_CORRECT_M),
        "max_byte_v40_L": ("A" * 2953, fast_qrcode.ERROR_CORRECT_L),
    }
    for name, (data, ec) in payloads.items():
        qr = fast_qrcode.QRCode(error_correction=ec, box_size=10, border=4)
        qr.add_data(data)
        qr.make(fit=True)
        mat = qr.get_matrix()
        h = hashlib.sha256()
        for row in mat:
            h.update(bytes(1 if cell else 0 for cell in row))
        assert len(mat) == fps[name]["size"]
        assert h.hexdigest() == fps[name]["sha256"]


def test_make_and_batch_rayon() -> None:
    img = fast_qrcode.make("hello world")
    assert img.to_bytes()[:8] == b"\x89PNG\r\n\x1a\n"

    items = [f"https://example.com/{i}".encode() for i in range(50)]
    pngs = fast_qrcode.make_batch_png(items, fast_qrcode.ERROR_CORRECT_L)
    svgs = fast_qrcode.make_batch_svg(items, fast_qrcode.ERROR_CORRECT_L)
    assert len(pngs) == 50
    assert len(svgs) == 50
    assert pngs[0] == fast_qrcode.make_png(items[0], fast_qrcode.ERROR_CORRECT_L)
    assert svgs[0] == fast_qrcode.make_svg(items[0], fast_qrcode.ERROR_CORRECT_L)
