"""Component 1 benchmark: Reed-Solomon encoding (Python `qrcode` vs Rust `fast_qrcode`)."""

from __future__ import annotations

import json
import random
import statistics
import time
import tracemalloc
from pathlib import Path
from typing import Any, Callable

import fast_qrcode
from qrcode.base import Polynomial, gexp


def py_rs_generator_poly(ec_count: int) -> Polynomial:
    poly = Polynomial([1], 0)
    for i in range(ec_count):
        poly = poly * Polynomial([1, gexp(i)], 0)
    return poly


def py_rs_encode(data: list[int], ec_count: int, gen: Polynomial | None = None) -> list[int]:
    if gen is None:
        gen = py_rs_generator_poly(ec_count)
    rem = Polynomial(data, ec_count) % gen
    rem_list = list(rem)
    if len(rem_list) < ec_count:
        rem_list = [0] * (ec_count - len(rem_list)) + rem_list
    return rem_list


def percentile(sorted_vals: list[float], p: float) -> float:
    idx = (len(sorted_vals) - 1) * p
    lo = int(idx)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = idx - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def measure(fn: Callable[[], Any], warmup: int = 10, iterations: int = 500) -> dict[str, Any]:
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
    rng = random.Random(99)
    b19 = bytes(rng.randrange(1, 256) for _ in range(19))
    b19_list = list(b19)

    b118 = bytes(rng.randrange(1, 256) for _ in range(118))
    b118_list = list(b118)

    v40_blocks = [bytes(rng.randrange(1, 256) for _ in range(118)) for _ in range(25)]
    v40_blocks_list = [list(b) for b in v40_blocks]

    cases = [
        ("v1_L_1blk_19B_7EC", lambda: py_rs_encode(b19_list, 7), lambda: fast_qrcode.rs_encode(b19, 7), 1000),
        ("v40_L_1blk_118B_30EC", lambda: py_rs_encode(b118_list, 30), lambda: fast_qrcode.rs_encode(b118, 30), 300),
        (
            "v40_L_25blks_full",
            lambda: [py_rs_encode(b, 30, py_rs_generator_poly(30)) for b in v40_blocks_list],
            lambda: fast_qrcode.rs_encode_batch(v40_blocks, 30),
            100,
        ),
    ]

    out: dict[str, Any] = {}
    print(f"{'Case':<24} {'Py Mean(us)':>12} {'Rs Mean(us)':>12} {'Speedup':>9} {'PyPeak(KB)':>11} {'RsPeak(KB)':>11}")
    print("-" * 84)
    for name, py_fn, rs_fn, iters in cases:
        py_res = measure(py_fn, warmup=10, iterations=iters)
        rs_res = measure(rs_fn, warmup=10, iterations=iters)
        speedup = py_res["mean_us"] / rs_res["mean_us"]
        out[name] = {"python": py_res, "rust": rs_res, "speedup": speedup}
        print(
            f"{name:<24} {py_res['mean_us']:>12.2f} {rs_res['mean_us']:>12.2f} "
            f"{speedup:>8.1f}x {py_res['py_peak_kb']:>11.1f} {rs_res['py_peak_kb']:>11.1f}"
        )

    Path("results").mkdir(exist_ok=True)
    Path("results/component1_rs.json").write_text(json.dumps(out, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
