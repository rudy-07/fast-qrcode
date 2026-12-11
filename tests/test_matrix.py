"""Parity tests for Component 3: Full QR Matrix Builder + 8-Mask Scoring vs `qrcode`."""

from __future__ import annotations

import json
import random

import fast_qrcode
import pytest
import qrcode
from qrcode.constants import ERROR_CORRECT_H, ERROR_CORRECT_L, ERROR_CORRECT_M, ERROR_CORRECT_Q


def py_matrix(data: bytes | str, ec: int) -> list[list[bool]]:
    qr = qrcode.QRCode(error_correction=ec, border=0)
    qr.add_data(data)
    qr.make(fit=True)
    return qr.get_matrix()


@pytest.mark.parametrize("ec", [ERROR_CORRECT_L, ERROR_CORRECT_M, ERROR_CORRECT_Q, ERROR_CORRECT_H])
def test_matrix_bit_exact_parity(ec: int) -> None:
    samples: list[bytes] = [
        b"",
        b"01234567",
        b"1" * 100,
        b"HELLO WORLD",
        b"https://example.com/qr/12",
        json.dumps({"id": 987654321, "user": "alice", "sig": "a" * 110}, separators=(",", ":")).encode(),
        b"A" * 2953 if ec == ERROR_CORRECT_L else b"A" * 400,
    ]
    for s in samples:
        py_mat = py_matrix(s, ec)
        rs_mat = fast_qrcode.make_matrix(s, ec, None, 20, None)
        assert rs_mat == py_mat, f"Matrix mismatch for len={len(s)}, ec={ec}"

        _, size, flat = fast_qrcode.make_matrix_flat(s, ec, None, 20, None)
        assert size == len(py_mat)
        assert list(flat) == [1 if cell else 0 for row in py_mat for cell in row]


def test_matrix_random_payloads() -> None:
    rng = random.Random(777)
    for _ in range(30):
        n = rng.randint(1, 500)
        s = bytes(rng.randrange(32, 127) for _ in range(n))
        ec = rng.choice([ERROR_CORRECT_L, ERROR_CORRECT_M, ERROR_CORRECT_Q, ERROR_CORRECT_H])
        assert fast_qrcode.make_matrix(s, ec, None, 20, None) == py_matrix(s, ec)
