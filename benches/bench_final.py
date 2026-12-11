"""Final end-to-end benchmark comparing `fast_qrcode` drop-in API + `rayon` batching against `results/baseline.json`."""

from __future__ import annotations

import io
import json
import statistics
import time
import tracemalloc
from pathlib import Path
from typing import Any, Callable

import fast_qrcode
from qrcode.image.svg import SvgPathImage


PAYLOADS: dict[str, tuple[str, int]] = {
    "short_url_L": ("https://example.com/qr/12", fast_qrcode.ERROR_CORRECT_L),
    "short_url_H": ("https://example.com/qr/12", fast_qrcode.ERROR_CORRECT_H),
    "numeric_100_M": ("1" * 100, fast_qrcode.ERROR_CORRECT_M),
    "medium_json_M": (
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
        ),
        fast_qrcode.ERROR_CORRECT_M,
    ),
    "max_byte_v40_L": ("A" * 2953, fast_qrcode.ERROR_CORRECT_L),
}


def percentile(sorted_vals: list[float], p: float) -> float:
    idx = (len(sorted_vals) - 1) * p
    lo = int(idx)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = idx - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def measure(fn: Callable[[], Any], warmup: int = 5, iterations: int = 100) -> dict[str, Any]:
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
        "throughput_ops_sec": 1e9 / mean_ns,
        "py_peak_alloc_kb": peak / 1024.0,
    }


def rs_matrix(data: str, ec: int) -> list[list[bool]]:
    qr = fast_qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    return qr.get_matrix()


def rs_svg(data: str, ec: int) -> bytes:
    qr = fast_qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    return qr.make_image(image_factory=SvgPathImage).to_string()


def rs_png(data: str, ec: int) -> bytes:
    qr = fast_qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    buf = io.BytesIO()
    qr.make_image().save(buf, format="PNG")
    return buf.getvalue()


def rs_ascii(data: str, ec: int) -> str:
    qr = fast_qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    buf = io.StringIO()
    qr.print_ascii(out=buf, invert=False)
    return buf.getvalue()


def main() -> None:
    baseline = json.loads(Path("results/baseline.json").read_text(encoding="utf-8"))["benchmarks"]
    comp: dict[str, Any] = {}

    print(f"{'Benchmark':<34} {'Py Mean(us)':>12} {'Rs Mean(us)':>12} {'Speedup':>9} {'PyPeak(KB)':>11} {'RsPeak(KB)':>11}")
    print("-" * 94)

    for name, (payload, ec) in PAYLOADS.items():
        iters = 30 if "v40" in name else 200
        for kind, fn in [
            ("matrix", lambda p=payload, e=ec: rs_matrix(p, e)),
            ("svg", lambda p=payload, e=ec: rs_svg(p, e)),
            ("png", lambda p=payload, e=ec: rs_png(p, e)),
            ("ascii", lambda p=payload, e=ec: rs_ascii(p, e)),
        ]:
            key = f"{kind}/{name}"
            rs_res = measure(fn, warmup=5, iterations=iters)
            py_res = baseline[key]
            sp = py_res["mean_us"] / rs_res["mean_us"]
            comp[key] = {"python": py_res, "rust": rs_res, "speedup": sp}
            print(
                f"{key:<34} {py_res['mean_us']:>12.1f} {rs_res['mean_us']:>12.1f} "
                f"{sp:>8.1f}x {py_res['py_peak_alloc_kb']:>11.1f} {rs_res['py_peak_alloc_kb']:>11.1f}"
            )

    batch_items = [f"https://example.com/item/{i:05d}".encode() for i in range(500)]
    rs_batch_png = measure(
        lambda: fast_qrcode.make_batch_png(batch_items, fast_qrcode.ERROR_CORRECT_L),
        warmup=2,
        iterations=10,
    )
    rs_batch_svg = measure(
        lambda: fast_qrcode.make_batch_svg(batch_items, fast_qrcode.ERROR_CORRECT_L),
        warmup=2,
        iterations=10,
    )
    py_seq_ref = baseline["batch_500_seq/short_url_L"]
    comp["batch_500_rayon_png"] = {
        "python_seq_matrix_only": py_seq_ref,
        "rust_rayon_png": rs_batch_png,
        "speedup_vs_py_matrix_seq": py_seq_ref["mean_us"] / rs_batch_png["mean_us"],
    }
    comp["batch_500_rayon_svg"] = {
        "python_seq_matrix_only": py_seq_ref,
        "rust_rayon_svg": rs_batch_svg,
        "speedup_vs_py_matrix_seq": py_seq_ref["mean_us"] / rs_batch_svg["mean_us"],
    }
    print(
        f"{'batch_500_rayon_png (vs py mat)':<34} {py_seq_ref['mean_us']:>12.1f} {rs_batch_png['mean_us']:>12.1f} "
        f"{py_seq_ref['mean_us'] / rs_batch_png['mean_us']:>8.1f}x {py_seq_ref['py_peak_alloc_kb']:>11.1f} {rs_batch_png['py_peak_alloc_kb']:>11.1f}"
    )
    print(
        f"{'batch_500_rayon_svg (vs py mat)':<34} {py_seq_ref['mean_us']:>12.1f} {rs_batch_svg['mean_us']:>12.1f} "
        f"{py_seq_ref['mean_us'] / rs_batch_svg['mean_us']:>8.1f}x {py_seq_ref['py_peak_alloc_kb']:>11.1f} {rs_batch_svg['py_peak_alloc_kb']:>11.1f}"
    )

    Path("results/final_comparison.json").write_text(json.dumps(comp, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
