"""Parity tests for Component 2: Data Encoder + Block Interleaving vs pure-Python `qrcode`."""

from __future__ import annotations

import json
import random

import fast_qrcode
import pytest
import qrcode
from qrcode.constants import ERROR_CORRECT_H, ERROR_CORRECT_L, ERROR_CORRECT_M, ERROR_CORRECT_Q


def py_create_data(data: bytes | str, ec: int, optimize: int = 20) -> tuple[int, bytes]:
    qr = qrcode.QRCode(error_correction=ec)
    qr.add_data(data, optimize=optimize)
    qr.best_fit(start=1)
    from qrcode.util import create_data as _py_create_data

    return qr.version, bytes(_py_create_data(qr.version, ec, qr.data_list))


@pytest.mark.parametrize("ec", [ERROR_CORRECT_L, ERROR_CORRECT_M, ERROR_CORRECT_Q, ERROR_CORRECT_H])
def test_encoder_parity_modes_and_versions(ec: int) -> None:
    samples: list[bytes] = [
        b"",
        b"01234567",
        b"1" * 100,
        b"HELLO WORLD 12345",
        b"https://example.com/qr/12",
        b"https://example.com/1234567890123456789012345/HELLO%20WORLD",
        json.dumps({"id": 987654321, "user": "alice", "sig": "a" * 110}, separators=(",", ":")).encode(),
        b"A" * 2953 if ec == ERROR_CORRECT_L else b"A" * 500,
        bytes(range(256)),
    ]
    for s in samples:
        py_ver, py_bytes = py_create_data(s, ec, optimize=20)
        rs_ver, rs_bytes = fast_qrcode.create_data(s, ec, None, 20)
        assert rs_ver == py_ver, f"Version mismatch for len={len(s)}, ec={ec}"
        assert rs_bytes == py_bytes, f"Codewords mismatch for len={len(s)}, ec={ec}"


def test_encoder_parity_random_mixed_chunks() -> None:
    rng = random.Random(2026)
    alphabet = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:abcdef{}[]"
    for _ in range(50):
        n = rng.randint(1, 600)
        s = "".join(rng.choice(alphabet) for _ in range(n)).encode()
        ec = rng.choice([ERROR_CORRECT_L, ERROR_CORRECT_M, ERROR_CORRECT_Q, ERROR_CORRECT_H])
        py_ver, py_bytes = py_create_data(s, ec, optimize=20)
        rs_ver, rs_bytes = fast_qrcode.create_data(s, ec, None, 20)
        assert (rs_ver, rs_bytes) == (py_ver, py_bytes)
