"""Parity tests for Component 1: GF(2^8) + Reed-Solomon vs pure-Python `qrcode`."""

from __future__ import annotations

import random

import fast_qrcode
import pytest
from qrcode.base import Polynomial, gexp


def py_rs_generator_poly(ec_count: int) -> Polynomial:
    poly = Polynomial([1], 0)
    for i in range(ec_count):
        poly = poly * Polynomial([1, gexp(i)], 0)
    return poly


def py_rs_encode(data: bytes, ec_count: int) -> bytes:
    if not any(data):
        return bytes(ec_count)
    gen = py_rs_generator_poly(ec_count)
    rem = Polynomial(list(data), ec_count) % gen
    rem_list = list(rem)
    if len(rem_list) < ec_count:
        rem_list = [0] * (ec_count - len(rem_list)) + rem_list
    return bytes(rem_list)


@pytest.mark.parametrize("ec_count", [7, 10, 13, 15, 16, 17, 18, 20, 22, 24, 26, 28, 30])
def test_rs_encode_parity_various_ec_counts(ec_count: int) -> None:
    rng = random.Random(42 + ec_count)
    for length in (1, 16, 19, 64, 118, 255):
        payload = bytes(rng.randrange(0, 256) for _ in range(length))
        assert fast_qrcode.rs_encode(payload, ec_count) == py_rs_encode(payload, ec_count)


def test_rs_encode_edge_cases() -> None:
    # All zeros
    assert fast_qrcode.rs_encode(b"\x00" * 32, 10) == b"\x00" * 10
    # Leading zeros
    payload = b"\x00\x00\x00\x12\x34\x56"
    assert fast_qrcode.rs_encode(payload, 10) == py_rs_encode(payload, 10)
    # All 0xFF
    payload_ff = b"\xff" * 118
    assert fast_qrcode.rs_encode(payload_ff, 30) == py_rs_encode(payload_ff, 30)


def test_rs_encode_batch_parity() -> None:
    rng = random.Random(1234)
    blocks = [bytes(rng.randrange(0, 256) for _ in range(118)) for _ in range(25)]
    rust_out = fast_qrcode.rs_encode_batch(blocks, 30)
    py_out = [py_rs_encode(b, 30) for b in blocks]
    assert rust_out == py_out
