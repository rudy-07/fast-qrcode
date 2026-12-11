"""Drop-in, Rust-accelerated replacement for `qrcode`."""

from __future__ import annotations

import io
import sys
from pathlib import Path
from typing import IO, Any

from fast_qrcode._native import (
    create_data,
    make_ascii,
    make_batch_png,
    make_batch_svg,
    make_matrix,
    make_matrix_flat,
    make_png,
    make_svg,
    rs_encode,
    rs_encode_batch,
)

ERROR_CORRECT_L = 1
ERROR_CORRECT_M = 0
ERROR_CORRECT_Q = 3
ERROR_CORRECT_H = 2

__all__ = [
    "ERROR_CORRECT_L",
    "ERROR_CORRECT_M",
    "ERROR_CORRECT_Q",
    "ERROR_CORRECT_H",
    "QRCode",
    "FastPngImage",
    "FastSvgImage",
    "make",
    "make_svg",
    "make_png",
    "make_ascii",
    "make_matrix",
    "make_matrix_flat",
    "make_batch_png",
    "make_batch_svg",
    "create_data",
    "rs_encode",
    "rs_encode_batch",
]


def _to_bytes(data: str | bytes | bytearray) -> bytes:
    if isinstance(data, str):
        return data.encode("utf-8")
    if isinstance(data, bytearray):
        return bytes(data)
    return data


class FastPngImage:
    """Lightweight PNG image wrapper compatible with `.save(stream_or_path)` and `.to_bytes()`."""

    def __init__(self, data: bytes) -> None:
        self._data = data

    def to_bytes(self) -> bytes:
        return self._data

    def save(self, stream: str | Path | IO[bytes], format: str | None = None) -> None:
        if isinstance(stream, (str, Path)):
            Path(stream).write_bytes(self._data)
        else:
            stream.write(self._data)


class FastSvgImage:
    """Lightweight SVG image wrapper compatible with `.to_string()` and `.save()`."""

    def __init__(self, data: bytes) -> None:
        self._data = data

    def to_string(self) -> bytes:
        return self._data

    def save(self, stream: str | Path | IO[bytes]) -> None:
        if isinstance(stream, (str, Path)):
            Path(stream).write_bytes(self._data)
        else:
            stream.write(self._data)


class QRCode:
    """Drop-in API-compatible wrapper backed by Rust `fast_qrcode._native`."""

    def __init__(
        self,
        version: int | None = None,
        error_correction: int = ERROR_CORRECT_M,
        box_size: int = 10,
        border: int = 4,
        mask_pattern: int | None = None,
    ) -> None:
        self.version = version
        self.error_correction = error_correction
        self.box_size = box_size
        self.border = border
        self.mask_pattern = mask_pattern
        self._chunks: list[bytes] = []
        self._optimize: int = 20
        self._flat: bytes | None = None
        self._size: int = 0
        self.modules: list[list[bool]] | None = None
        self.modules_count: int = 0

    def clear(self) -> None:
        self._chunks.clear()
        self._flat = None
        self._size = 0
        self.modules = None
        self.modules_count = 0

    def add_data(self, data: str | bytes | bytearray, optimize: int = 20) -> None:
        self._chunks.append(_to_bytes(data))
        self._optimize = optimize
        self._flat = None
        self.modules = None

    def _payload(self) -> bytes:
        return b"".join(self._chunks) if len(self._chunks) != 1 else self._chunks[0]

    def make(self, fit: bool = True) -> None:
        ver_arg = None if (fit and self.version is None) else self.version
        payload = self._payload()
        ver, size, flat = make_matrix_flat(
            payload,
            self.error_correction,
            ver_arg,
            self._optimize,
            self.mask_pattern,
        )
        self.version = ver
        self._size = size
        self._flat = flat
        self.modules_count = size

    def get_matrix(self) -> list[list[bool]]:
        if self._flat is None:
            self.make(fit=True)
        assert self._flat is not None
        b = self.border
        n = self._size
        flat = self._flat
        total = n + 2 * b
        empty_row = [False] * total
        out: list[list[bool]] = [empty_row.copy() for _ in range(b)]
        pad = [False] * b
        for r in range(n):
            off = r * n
            out.append(pad + [flat[off + c] != 0 for c in range(n)] + pad)
        for _ in range(b):
            out.append(empty_row.copy())
        return out

    def make_image(self, image_factory: Any = None, **kwargs: Any) -> Any:
        if image_factory is not None:
            name = getattr(image_factory, "__name__", "").lower()
            if "svg" in name:
                return FastSvgImage(self.make_svg())
        return FastPngImage(self.make_png())

    def make_png(self) -> bytes:
        return make_png(
            self._payload(),
            self.error_correction,
            self.version,
            self.box_size,
            self.border,
            self._optimize,
            self.mask_pattern,
        )

    def make_svg(self) -> bytes:
        return make_svg(
            self._payload(),
            self.error_correction,
            self.version,
            self.box_size,
            self.border,
            self._optimize,
            self.mask_pattern,
        )

    def print_ascii(self, out: IO[str] | None = None, tty: bool = False, invert: bool = False) -> None:
        if out is None:
            out = sys.stdout
        out.write(
            make_ascii(
                self._payload(),
                self.error_correction,
                self.version,
                self.border,
                invert,
                self._optimize,
                self.mask_pattern,
            )
        )


def make(
    data: str | bytes | bytearray,
    error_correction: int = ERROR_CORRECT_M,
    box_size: int = 10,
    border: int = 4,
) -> FastPngImage:
    return FastPngImage(
        make_png(_to_bytes(data), error_correction, None, box_size, border, 20, None)
    )
