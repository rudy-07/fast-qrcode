"""Component 4 benchmark: End-to-end SVG, PNG, ASCII, and multi-threaded batch (`qrcode` vs `fast_qrcode`)."""

from __future__ import annotations

import io
import json
import os
import statistics
import time
import tracemalloc
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any, Callable

import fast_qrcode
import qrcode
from qrcode.constants import ERROR_CORRECT_H, ERROR_CORRECT_L, ERROR_CORRECT_M
from qrcode.image.svg import SvgPathImage


def percentile(sorted_vals: list[float], p: float) -> float:
    idx = (len(sorted_vals) - 1) * p
    lo = int(idx)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = idx - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def measure(fn: Callable[[], Any], warmup: int = 3, iterations: int = 100) -> dict[str, Any]:
    for _ in range(warmup):
        fn()
    times_ns: list[float] = []
    for _ in range(iterations):
        t0 = time.perf_counter_ns()
        fn()
        t1 = time.perf_counter_ns()
        times_ns.append(float(t1 - t0))
    times_ns.sort()
    mean_ns = statistics.fmean(times_ns)

    tracemalloc.start()
    fn()
    _, peak = tracemalloc.get_traced_memory()
    tracemalloc.stop()

    return {
        "p50_us": percentile(times_ns, 0.50) / 1e3,
        "p95_us": percentile(times_ns, 0.95) / 1e3,
        "mean_us": mean_ns / 1e3,
        "ops_sec": 1e9 / mean_ns,
        "py_peak_kb": peak / 1024.0,
    }


def py_svg(data: bytes, ec: int) -> bytes:
    qr = qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    return qr.make_image(image_factory=SvgPathImage).to_string()


def py_png(data: bytes, ec: int) -> bytes:
    qr = qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    buf = io.BytesIO()
    qr.make_image(fill_color="black", back_color="white").save(buf, format="PNG")
    return buf.getvalue()


def py_ascii(data: bytes, ec: int) -> str:
    qr = qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    buf = io.StringIO()
    qr.print_ascii(out=buf, invert=False)
    return buf.getvalue()


def main() -> None:
    payloads = [
        ("short_url_L", b"https://example.com/qr/12", ERROR_CORRECT_L, 200),
        ("short_url_H", b"https://example.com/qr/12", ERROR_CORRECT_H, 200),
        (
            "medium_json_M",
            json.dumps(
                {
                    "id": 987654321,
                    "user": "alice_bench",
                    "role": "admin",
                    "scopes": ["read", "write", "export"],
                    "ts": "2026-12-11T00:00:00Z",
                    "meta": {"region": "us-east-1", "tier": "enterprise", "seq": 42},
                    "sig": "a" * 110,
                },
                separators=(",", ":"),
            ).encode(),
            ERROR_CORRECT_M,
            80,
        ),
        ("max_byte_v40_L", b"A" * 2953, ERROR_CORRECT_L, 20),
    ]

    out: dict[str, Any] = {}
    print(f"{'Benchmark':<28} {'Py Mean(us)':>12} {'Rs Mean(us)':>12} {'Speedup':>9} {'PyPeak(KB)':>11} {'RsPeak(KB)':>11}")
    print("-" * 88)

    for name, data, ec, iters in payloads:
        for kind, py_fn, rs_fn in [
            ("svg", lambda d=data, e=ec: py_svg(d, e), lambda d=data, e=ec: fast_qrcode.make_svg(d, e, None, 10, 4, 20, None)),
            ("png", lambda d=data, e=ec: py_png(d, e), lambda d=data, e=ec: fast_qrcode.make_png(d, e, None, 10, 4, 20, None)),
            ("ascii", lambda d=data, e=ec: py_ascii(d, e), lambda d=data, e=ec: fast_qrcode.make_ascii(d, e, None, 4, False, 20, None)),
        ]:
            key = f"{kind}/{name}"
            py_res = measure(py_fn, warmup=3, iterations=iters)
            rs_res = measure(rs_fn, warmup=3, iterations=iters)
            sp = py_res["mean_us"] / rs_res["mean_us"]
            out[key] = {"python": py_res, "rust": rs_res, "speedup": sp}
            print(
                f"{key:<28} {py_res['mean_us']:>12.1f} {rs_res['mean_us']:>12.1f} "
                f"{sp:>8.1f}x {py_res['py_peak_kb']:>11.1f} {rs_res['py_peak_kb']:>11.1f}"
            )

    # Batch 500 PNGs: sequential Python vs 12-thread Rust (GIL released)
    items = [f"https://example.com/item/{i:05d}".encode() for i in range(500)]
    workers = os.cpu_count() or 4

    def py_batch_png() -> None:
        for it in items:
            py_png(it, ERROR_CORRECT_L)

    def rs_batch_png_threads() -> None:
        with ThreadPoolExecutor(max_workers=workers) as pool:
            list(pool.map(lambda it: fast_qrcode.make_png(it, ERROR_CORRECT_L, None, 10, 4, 20, None), items))

    py_b = measure(py_batch_png, warmup=1, iterations=3)
    rs_b = measure(rs_batch_png_threads, warmup=1, iterations=5)
    sp_b = py_b["mean_us"] / rs_b["mean_us"]
    out[f"batch_500_png_{workers}w"] = {"python": py_b, "rust": rs_b, "speedup": sp_b}
    print(
        f"{f'batch_500_png_{workers}w':<28} {py_b['mean_us']:>12.1f} {rs_b['mean_us']:>12.1f} "
        f"{sp_b:>8.1f}x {py_b['py_peak_kb']:>11.1f} {rs_b['py_peak_kb']:>11.1f}"
    )

    Path("results").mkdir(exist_ok=True)
    Path("results/component4_render.json").write_text(json.dumps(out, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
