from pathlib import Path
from typing import IO, Any

ERROR_CORRECT_L: int
ERROR_CORRECT_M: int
ERROR_CORRECT_Q: int
ERROR_CORRECT_H: int

class FastPngImage:
    def __init__(self, data: bytes) -> None: ...
    def to_bytes(self) -> bytes: ...
    def save(self, stream: str | Path | IO[bytes], format: str | None = None) -> None: ...

class FastSvgImage:
    def __init__(self, data: bytes) -> None: ...
    def to_string(self) -> bytes: ...
    def save(self, stream: str | Path | IO[bytes]) -> None: ...

class QRCode:
    version: int | None
    error_correction: int
    box_size: int
    border: int
    mask_pattern: int | None
    modules_count: int
    def __init__(
        self,
        version: int | None = None,
        error_correction: int = ...,
        box_size: int = 10,
        border: int = 4,
        mask_pattern: int | None = None,
    ) -> None: ...
    def clear(self) -> None: ...
    def add_data(self, data: str | bytes | bytearray, optimize: int = 20) -> None: ...
    def make(self, fit: bool = True) -> None: ...
    def get_matrix(self) -> list[list[bool]]: ...
    def make_image(self, image_factory: Any = None, **kwargs: Any) -> Any: ...
    def make_png(self) -> bytes: ...
    def make_svg(self) -> bytes: ...
    def print_ascii(self, out: IO[str] | None = None, tty: bool = False, invert: bool = False) -> None: ...

def make(
    data: str | bytes | bytearray,
    error_correction: int = ...,
    box_size: int = 10,
    border: int = 4,
) -> FastPngImage: ...

def rs_encode(data: bytes, ec_count: int) -> bytes: ...
def rs_encode_batch(blocks: list[bytes], ec_count: int) -> list[bytes]: ...
def create_data(
    data: bytes,
    error_correction: int = 0,
    version: int | None = None,
    optimize: int = 20,
) -> tuple[int, bytes]: ...
def make_matrix_flat(
    data: bytes,
    error_correction: int = 0,
    version: int | None = None,
    optimize: int = 20,
    mask_pattern: int | None = None,
) -> tuple[int, int, bytes]: ...
def make_matrix(
    data: bytes,
    error_correction: int = 0,
    version: int | None = None,
    optimize: int = 20,
    mask_pattern: int | None = None,
) -> list[list[bool]]: ...
def make_svg(
    data: bytes,
    error_correction: int = 0,
    version: int | None = None,
    box_size: int = 10,
    border: int = 4,
    optimize: int = 20,
    mask_pattern: int | None = None,
) -> bytes: ...
def make_png(
    data: bytes,
    error_correction: int = 0,
    version: int | None = None,
    box_size: int = 10,
    border: int = 4,
    optimize: int = 20,
    mask_pattern: int | None = None,
) -> bytes: ...
def make_ascii(
    data: bytes,
    error_correction: int = 0,
    version: int | None = None,
    border: int = 4,
    invert: bool = False,
    optimize: int = 20,
    mask_pattern: int | None = None,
) -> str: ...
def make_batch_png(
    items: list[bytes],
    error_correction: int = 0,
    version: int | None = None,
    box_size: int = 10,
    border: int = 4,
    optimize: int = 20,
    mask_pattern: int | None = None,
) -> list[bytes]: ...
def make_batch_svg(
    items: list[bytes],
    error_correction: int = 0,
    version: int | None = None,
    box_size: int = 10,
    border: int = 4,
    optimize: int = 20,
    mask_pattern: int | None = None,
) -> list[bytes]: ...
