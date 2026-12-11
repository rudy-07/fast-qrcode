"""Component 3 benchmark: End-to-end Matrix Generation (`qrcode` vs `fast_qrcode`)."""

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


def py_make_matrix(data: bytes, ec: int) -> list[list[bool]]:
    qr = qrcode.QRCode(error_correction=ec, border=0)
    qr.add_data(data)
    qr.make(fit=True)
    return qr.get_matrix()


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
        ("short_url_L", b"https://example.com/qr/12", ERROR_CORRECT_L, 300),
        ("short_url_H", b"https://example.com/qr/12", ERROR_CORRECT_H, 300),
        ("numeric_100_M", b"1" * 100, ERROR_CORRECT_M, 300),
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
            100,
        ),
        ("max_byte_v40_L", b"A" * 2953, ERROR_CORRECT_L, 30),
    ]

    out: dict[str, Any] = {}
    print(f"{'Case':<18} {'Py(us)':>10} {'RsFlat(us)':>11} {'Speedup':>9} {'RsList(us)':>11} {'Speedup':>9}")
    print("-" * 74)
    for name, data, ec, iters in payloads:
        py_res = measure(lambda d=data, e=ec: py_make_matrix(d, e), warmup=5, iterations=iters)
        rs_flat = measure(
            lambda d=data, e=ec: fast_qrcode.make_matrix_flat(d, e, None, 20, None),
            warmup=5,
            iterations=iters,
        )
        rs_list = measure(
            lambda d=data, e=ec: fast_qrcode.make_matrix(d, e, None, 20, None),
            warmup=5,
            iterations=iters,
        )
        sp_flat = py_res["mean_us"] / rs_flat["mean_us"]
        sp_list = py_res["mean_us"] / rs_list["mean_us"]
        out[name] = {
            "python": py_res,
            "rust_flat": rs_flat,
            "rust_list": rs_list,
            "speedup_flat": sp_flat,
            "speedup_list": sp_list,
        }
        print(
            f"{name:<18} {py_res['mean_us']:>10.1f} {rs_flat['mean_us']:>11.1f} "
            f"{sp_flat:>8.1f}x {rs_list['mean_us']:>11.1f} {sp_list:>8.1f}x"
        )

    Path("results").mkdir(exist_ok=True)
    Path("results/component3_matrix.json").write_text(json.dumps(out, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
