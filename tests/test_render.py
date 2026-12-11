"""Parity tests for Component 4: SVG, 1-bit PNG, and ASCII renderers vs `qrcode`."""

from __future__ import annotations

import io
import xml.etree.ElementTree as ET

import fast_qrcode
import pytest
import qrcode
from PIL import Image
from qrcode.constants import ERROR_CORRECT_H, ERROR_CORRECT_L, ERROR_CORRECT_M


@pytest.mark.parametrize(
    "payload,ec",
    [
        (b"https://example.com/qr/12", ERROR_CORRECT_L),
        (b"https://example.com/qr/12", ERROR_CORRECT_H),
        (b"1" * 100, ERROR_CORRECT_M),
        (b"A" * 500, ERROR_CORRECT_L),
    ],
)
def test_png_pixel_exact_parity(payload: bytes, ec: int) -> None:
    qr = qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(payload)
    qr.make(fit=True)
    py_img = qr.make_image(fill_color="black", back_color="white").get_image().convert("1")

    rs_png = fast_qrcode.make_png(payload, ec, None, 10, 4, 20, None)
    rs_img = Image.open(io.BytesIO(rs_png)).convert("1")

    assert rs_img.size == py_img.size
    assert list(rs_img.getdata()) == list(py_img.getdata())


def test_svg_valid_xml_and_dimensions() -> None:
    svg_bytes = fast_qrcode.make_svg(b"https://example.com/qr/12", ERROR_CORRECT_L, None, 10, 4, 20, None)
    root = ET.fromstring(svg_bytes)
    assert root.tag.endswith("svg")
    # Version 2 = 25x25 + 2*4 border = 33 modules * 10 = 330
    assert root.attrib["viewBox"] == "0 0 330 330"
    paths = [el for el in root if el.tag.endswith("path")]
    assert len(paths) == 1
    assert paths[0].attrib["d"].startswith("M")


def test_ascii_exact_parity() -> None:
    payload = b"https://example.com/qr/12"
    qr = qrcode.QRCode(error_correction=ERROR_CORRECT_L, border=4)
    qr.add_data(payload)
    qr.make(fit=True)
    buf = io.StringIO()
    qr.print_ascii(out=buf, invert=False)

    rs_ascii = fast_qrcode.make_ascii(payload, ERROR_CORRECT_L, None, 4, False, 20, None)
    assert rs_ascii == buf.getvalue()
