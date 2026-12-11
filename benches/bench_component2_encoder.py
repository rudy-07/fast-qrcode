"""Component 2 benchmark: Full data encoding + RS interleaving (Python `qrcode` vs Rust `fast_qrcode`)."""

from __future__ import annotations

import json
import statistics
import time
import tracemalloc
from pathlib import Path
from typing import Any, Callable

import fast_qrcode
import qrcode
from qrcode.constants import ERROR_CORRECT_H, ERROR_CORRECT_L, ERROR_CORRECT_M
from qrcode.util import create_data as py_util_create_data


def py_create_data(data: bytes, ec: int) -> tuple[int, list[int]]:
    qr = qrcode.QRCode(error_correction=ec)
    qr.add_data(data, optimize=20)
    v = qr.best_fit(start=1)
    return v, py_util_create_data(v, ec, qr.data_list)


def percentile(sorted_vals: list[float], p: float) -> float:
    idx = (len(sorted_vals) - 1) * p
    lo = int(idx)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = idx - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def measure(fn: Callable[[], Any], warmup: int = 5, iterations: int = 200) -> dict[str, Any]:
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


def main() -> None:
    payloads = [
        ("short_url_L", b"https://example.com/qr/12", ERROR_CORRECT_L, 500),
        ("short_url_H", b"https://example.com/qr/12", ERROR_CORRECT_H, 500),
        ("numeric_100_M", b"1" * 100, ERROR_CORRECT_M, 500),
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
            200,
        ),
        ("max_byte_v40_L", b"A" * 2953, ERROR_CORRECT_L, 50),
    ]

    out: dict[str, Any] = {}
    print(f"{'Case':<20} {'Py Mean(us)':>12} {'Rs Mean(us)':>12} {'Speedup':>9} {'PyPeak(KB)':>11} {'RsPeak(KB)':>11}")
    print("-" * 80)
    for name, data, ec, iters in payloads:
        py_res = measure(lambda d=data, e=ec: py_create_data(d, e), warmup=5, iterations=iters)
        rs_res = measure(lambda d=data, e=ec: fast_qrcode.create_data(d, e, None, 20), warmup=5, iterations=iters)
        speedup = py_res["mean_us"] / rs_res["mean_us"]
        out[name] = {"python": py_res, "rust": rs_res, "speedup": speedup}
        print(
            f"{name:<20} {py_res['mean_us']:>12.2f} {rs_res['mean_us']:>12.2f} "
            f"{speedup:>8.1f}x {py_res['py_peak_kb']:>11.1f} {rs_res['py_peak_kb']:>11.1f}"
        )

    Path("results").mkdir(exist_ok=True)
    Path("results/component2_encoder.json").write_text(json.dumps(out, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
