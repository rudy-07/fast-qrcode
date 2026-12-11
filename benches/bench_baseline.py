"""Reproducible baseline benchmark suite for pure-Python `qrcode`."""

from __future__ import annotations

import hashlib
import io
import json
import os
import platform
import statistics
import sys
import time
import tracemalloc
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any, Callable

import psutil
import qrcode
from qrcode.constants import ERROR_CORRECT_H, ERROR_CORRECT_L, ERROR_CORRECT_M
from qrcode.image.svg import SvgPathImage

PAYLOADS: dict[str, tuple[str | bytes, int]] = {
    "short_url_L": ("https://example.com/qr/12", ERROR_CORRECT_L),
    "short_url_H": ("https://example.com/qr/12", ERROR_CORRECT_H),
    "numeric_100_M": ("1" * 100, ERROR_CORRECT_M),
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
        ERROR_CORRECT_M,
    ),
    "max_byte_v40_L": ("A" * 2953, ERROR_CORRECT_L),
}


def percentile(sorted_vals: list[float], p: float) -> float:
    if not sorted_vals:
        return 0.0
    idx = (len(sorted_vals) - 1) * p
    lo = int(idx)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = idx - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def measure_fn(
    fn: Callable[[], Any],
    warmup: int = 5,
    iterations: int = 100,
) -> dict[str, Any]:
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
    std_ns = statistics.stdev(times_ns) if len(times_ns) > 1 else 0.0

    # Measure Python heap allocations on a single clean call
    tracemalloc.start()
    fn()
    _, peak_bytes = tracemalloc.get_traced_memory()
    tracemalloc.stop()

    return {
        "iterations": iterations,
        "min_us": times_ns[0] / 1e3,
        "p50_us": percentile(times_ns, 0.50) / 1e3,
        "p95_us": percentile(times_ns, 0.95) / 1e3,
        "p99_us": percentile(times_ns, 0.99) / 1e3,
        "max_us": times_ns[-1] / 1e3,
        "mean_us": mean_ns / 1e3,
        "stdev_us": std_ns / 1e3,
        "throughput_ops_sec": 1e9 / mean_ns if mean_ns > 0 else 0.0,
        "py_peak_alloc_kb": peak_bytes / 1024.0,
    }


def make_matrix(data: str | bytes, ec: int) -> list[list[bool]]:
    qr = qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    return qr.get_matrix()


def make_svg_bytes(data: str | bytes, ec: int) -> bytes:
    qr = qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    img = qr.make_image(image_factory=SvgPathImage)
    return img.to_string()


def make_png_bytes(data: str | bytes, ec: int) -> bytes:
    qr = qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    img = qr.make_image(fill_color="black", back_color="white")
    buf = io.BytesIO()
    img.save(buf, format="PNG")
    return buf.getvalue()


def make_ascii(data: str | bytes, ec: int) -> str:
    qr = qrcode.QRCode(error_correction=ec, box_size=10, border=4)
    qr.add_data(data)
    qr.make(fit=True)
    buf = io.StringIO()
    qr.print_ascii(out=buf, invert=False)
    return buf.getvalue()


def matrix_fingerprint(mat: list[list[bool]]) -> dict[str, Any]:
    h = hashlib.sha256()
    for row in mat:
        h.update(bytes(1 if cell else 0 for cell in row))
    return {"size": len(mat), "sha256": h.hexdigest()}


def run_batch_seq(items: list[str]) -> int:
    count = 0
    for item in items:
        make_matrix(item, ERROR_CORRECT_L)
        count += 1
    return count


def run_batch_threads(items: list[str], workers: int) -> int:
    with ThreadPoolExecutor(max_workers=workers) as pool:
        list(pool.map(lambda s: make_matrix(s, ERROR_CORRECT_L), items))
    return len(items)


def main() -> None:
    proc = psutil.Process(os.getpid())
    env_info = {
        "python_version": sys.version.split()[0],
        "platform": platform.platform(),
        "machine": platform.machine(),
        "cpu_count_logical": os.cpu_count(),
        "qrcode_version": getattr(qrcode, "__version__", "unknown"),
        "rss_start_mb": proc.memory_info().rss / (1024 * 1024),
    }

    results: dict[str, Any] = {
        "environment": env_info,
        "fingerprints": {},
        "benchmarks": {},
    }

    for name, (payload, ec) in PAYLOADS.items():
        iters = 30 if "v40" in name else 200
        mat = make_matrix(payload, ec)
        results["fingerprints"][name] = matrix_fingerprint(mat)

        results["benchmarks"][f"matrix/{name}"] = measure_fn(
            lambda p=payload, e=ec: make_matrix(p, e), warmup=5, iterations=iters
        )
        results["benchmarks"][f"svg/{name}"] = measure_fn(
            lambda p=payload, e=ec: make_svg_bytes(p, e), warmup=5, iterations=iters
        )
        results["benchmarks"][f"png/{name}"] = measure_fn(
            lambda p=payload, e=ec: make_png_bytes(p, e), warmup=3, iterations=max(20, iters // 2)
        )
        results["benchmarks"][f"ascii/{name}"] = measure_fn(
            lambda p=payload, e=ec: make_ascii(p, e), warmup=5, iterations=iters
        )

    batch_items = [f"https://example.com/item/{i:05d}" for i in range(500)]
    results["benchmarks"]["batch_500_seq/short_url_L"] = measure_fn(
        lambda: run_batch_seq(batch_items), warmup=1, iterations=5
    )
    workers = os.cpu_count() or 4
    results["benchmarks"][f"batch_500_threads_{workers}w/short_url_L"] = measure_fn(
        lambda: run_batch_threads(batch_items, workers), warmup=1, iterations=5
    )

    results["environment"]["rss_end_mb"] = proc.memory_info().rss / (1024 * 1024)

    out_dir = Path("results")
    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / "baseline.json"
    out_path.write_text(json.dumps(results, indent=2), encoding="utf-8")

    # Print summary table
    print(f"Python {env_info['python_version']} | qrcode {env_info['qrcode_version']} | CPUs: {env_info['cpu_count_logical']}")
    print(f"{'Benchmark':<40} {'p50 (us)':>10} {'p95 (us)':>10} {'Mean (us)':>10} {'Ops/sec':>10} {'PyPeak(KB)':>11}")
    print("-" * 96)
    for k, v in results["benchmarks"].items():
        print(
            f"{k:<40} {v['p50_us']:>10.1f} {v['p95_us']:>10.1f} {v['mean_us']:>10.1f} "
            f"{v['throughput_ops_sec']:>10.1f} {v['py_peak_alloc_kb']:>11.1f}"
        )
    print(f"\nSaved: {out_path}")


if __name__ == "__main__":
    main()
