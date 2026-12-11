"""Generate clean, publication-quality charts from benchmark JSON results."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import matplotlib
import matplotlib.pyplot as plt
import numpy as np

matplotlib.use("Agg")

RESULTS_DIR = Path("results")
CHARTS_DIR = RESULTS_DIR / "charts"

# Modern palette
BG_COLOR = "#F8FAFC"
CARD_BG = "#FFFFFF"
TEXT_DARK = "#0F172A"
TEXT_MUTED = "#475569"
GRID_COLOR = "#E2E8F0"
PY_COLOR = "#F43F5E"      # Rose for pure Python
PY_LIGHT = "#FDA4AF"
RS_COLOR = "#2563EB"      # Royal Blue for Rust QRCode
RS_FAST = "#0EA5E9"       # Sky Blue for Rust Direct / Native
ACCENT_GREEN = "#10B981"  # Emerald for Rayon / Speedup badges

FOOTER = "Env: Python 3.11.9 | qrcode 8.2 | Rust 1.98.1 + PyO3 0.23 (--release) | 12 logical CPUs | Windows"


def setup_style() -> None:
    plt.rcParams.update(
        {
            "figure.facecolor": BG_COLOR,
            "axes.facecolor": CARD_BG,
            "axes.edgecolor": "#CBD5E1",
            "axes.linewidth": 0.8,
            "axes.titlesize": 13,
            "axes.titleweight": "bold",
            "axes.labelsize": 10.5,
            "axes.labelcolor": TEXT_DARK,
            "xtick.color": TEXT_MUTED,
            "ytick.color": TEXT_MUTED,
            "xtick.labelsize": 9.5,
            "ytick.labelsize": 9.5,
            "font.family": "sans-serif",
            "font.sans-serif": ["Segoe UI", "DejaVu Sans", "Arial"],
            "legend.frameon": True,
            "legend.facecolor": CARD_BG,
            "legend.edgecolor": "#E2E8F0",
            "legend.fontsize": 9.5,
        }
    )


def style_ax(ax: plt.Axes, grid_axis: str = "x") -> None:
    ax.spines["top"].set_visible(False)
    ax.spines["right"].set_visible(False)
    ax.grid(axis=grid_axis, linestyle="--", linewidth=0.7, color=GRID_COLOR, alpha=0.9, zorder=0)
    ax.set_axisbelow(True)


def fmt_us(us: float) -> str:
    if us >= 1_000_000:
        return f"{us / 1e6:.2f} s"
    if us >= 1_000:
        return f"{us / 1e3:.2f} ms"
    return f"{us:.1f} µs"


def load_json(name: str) -> dict[str, Any]:
    return json.loads((RESULTS_DIR / name).read_text(encoding="utf-8"))


def chart_1_component_speedups() -> None:
    c1 = load_json("component1_rs.json")
    c2 = load_json("component2_encoder.json")
    c3 = load_json("component3_matrix.json")
    c4 = load_json("component4_render.json")

    fig, axes = plt.subplots(2, 2, figsize=(15, 9.5))
    fig.suptitle(
        "Component-by-Component Speedup Progression (Rust vs Pure Python `qrcode`)",
        fontsize=16,
        fontweight="bold",
        color=TEXT_DARK,
        y=0.97,
    )
    fig.text(
        0.5,
        0.935,
        "Higher is better — measured mean latency reduction across each isolated subsystem",
        ha="center",
        fontsize=10.5,
        color=TEXT_MUTED,
    )

    panels = [
        (
            axes[0, 0],
            "Component 1: GF(2⁸) + Reed-Solomon",
            [
                ("v1-L (19B, 7 EC)", c1["v1_L_1blk_19B_7EC"]),
                ("v40-L (118B, 30 EC)", c1["v40_L_1blk_118B_30EC"]),
                ("v40-L (25 blocks)", c1["v40_L_25blks_full"]),
            ],
            RS_COLOR,
        ),
        (
            axes[0, 1],
            "Component 2: Encoder + RS Interleaving",
            [
                ("short_url_L (v2)", c2["short_url_L"]),
                ("numeric_100_M (v2)", c2["numeric_100_M"]),
                ("medium_json_M (v11)", c2["medium_json_M"]),
                ("max_byte_v40_L (2953B)", c2["max_byte_v40_L"]),
            ],
            "#4F46E5",
        ),
        (
            axes[1, 0],
            "Component 3: Matrix + 8-Mask Scoring",
            [
                ("short_url_L (25×25)", c3["short_url_L"]),
                ("numeric_100_M (25×25)", c3["numeric_100_M"]),
                ("medium_json_M (61×61)", c3["medium_json_M"]),
                ("max_byte_v40_L (177×177)", c3["max_byte_v40_L"]),
            ],
            RS_FAST,
        ),
        (
            axes[1, 1],
            "Component 4: Native Renderers (End-to-End)",
            [
                ("SVG short_url_L", c4["svg/short_url_L"]),
                ("PNG short_url_L", c4["png/short_url_L"]),
                ("SVG max_byte_v40_L", c4["svg/max_byte_v40_L"]),
                ("PNG max_byte_v40_L", c4["png/max_byte_v40_L"]),
                ("Batch 500 PNG (12T)", c4["batch_500_png_12w"]),
            ],
            ACCENT_GREEN,
        ),
    ]

    for ax, title, items, color in panels:
        style_ax(ax, "x")
        labels = [it[0] for it in items]
        speedups = []
        notes = []
        for _, d in items:
            if "speedup" in d:
                sp = d["speedup"]
                py_u = d["python"]["mean_us"]
                rs_u = d["rust"]["mean_us"]
            else:
                sp = d["speedup_flat"]
                py_u = d["python"]["mean_us"]
                rs_u = d["rust_flat"]["mean_us"]
            speedups.append(sp)
            notes.append(f"{sp:.1f}x  ({fmt_us(py_u)} → {fmt_us(rs_u)})")

        y = np.arange(len(labels))
        bars = ax.barh(y, speedups, height=0.56, color=color, edgecolor="none", zorder=3)
        ax.set_yticks(y)
        ax.set_yticklabels(labels)
        ax.invert_yaxis()
        ax.set_xlabel("Speedup Multiplier (×)")
        ax.set_title(title, loc="left", pad=10, color=TEXT_DARK)
        max_sp = max(speedups)
        ax.set_xlim(0, max_sp * 1.48)

        for bar, note in zip(bars, notes):
            ax.text(
                bar.get_width() + max_sp * 0.025,
                bar.get_y() + bar.get_height() / 2,
                note,
                va="center",
                ha="left",
                fontsize=9,
                fontweight="bold",
                color=TEXT_DARK,
            )

    fig.text(0.5, 0.015, FOOTER, ha="center", fontsize=8.5, color=TEXT_MUTED)
    plt.tight_layout(rect=[0.01, 0.035, 0.99, 0.92])
    fig.savefig(CHARTS_DIR / "01_component_speedups.png", dpi=300)
    plt.close(fig)


def chart_2_end_to_end_latency() -> None:
    fin = load_json("final_comparison.json")
    c4 = load_json("component4_render.json")

    groups = [
        ("short_url_L\n(v2, 25B)", "short_url_L"),
        ("medium_json_M\n(v11, 219B)", "medium_json_M"),
        ("max_byte_v40_L\n(v40, 2953B)", "max_byte_v40_L"),
    ]
    kinds = [
        ("matrix", "Matrix Generation (`QRCode.make`)"),
        ("svg", "SVG Rendering (`SvgPathImage`)"),
        ("png", "PNG Rendering (`make_image`)"),
        ("ascii", "ASCII Rendering (`print_ascii`)"),
    ]

    fig, axes = plt.subplots(2, 2, figsize=(15, 9.5))
    fig.suptitle(
        "End-to-End Mean Latency: Pure Python `qrcode` vs Rust `fast_qrcode`",
        fontsize=16,
        fontweight="bold",
        color=TEXT_DARK,
        y=0.97,
    )
    fig.text(
        0.5,
        0.935,
        "Lower is better (log scale) — comparing drop-in `QRCode` class & direct native API against `qrcode` 8.2",
        ha="center",
        fontsize=10.5,
        color=TEXT_MUTED,
    )

    for ax, (kind, title) in zip(axes.flat, kinds):
        style_ax(ax, "y")
        x = np.arange(len(groups))
        w = 0.26

        py_vals = [fin[f"{kind}/{g[1]}"]["python"]["mean_us"] for g in groups]
        rs_cls_vals = [fin[f"{kind}/{g[1]}"]["rust"]["mean_us"] for g in groups]
        if kind == "matrix":
            # Use component3 flat for direct native
            c3 = load_json("component3_matrix.json")
            rs_dir_vals = [c3[g[1]]["rust_flat"]["mean_us"] for g in groups]
            dir_label = "Rust Direct (`make_matrix_flat`)"
        else:
            rs_dir_vals = [c4[f"{kind}/{g[1]}"]["rust"]["mean_us"] for g in groups]
            dir_label = f"Rust Direct (`make_{kind}`)"

        b1 = ax.bar(x - w, py_vals, width=w, label="Pure Python (`qrcode`)", color=PY_COLOR, zorder=3)
        b2 = ax.bar(x, rs_cls_vals, width=w, label="Rust Drop-in (`QRCode`)", color=RS_COLOR, zorder=3)
        b3 = ax.bar(x + w, rs_dir_vals, width=w, label=dir_label, color=RS_FAST, zorder=3)

        ax.set_yscale("log")
        ax.set_xticks(x)
        ax.set_xticklabels([g[0] for g in groups])
        ax.set_ylabel("Mean Latency (µs, log scale)")
        ax.set_title(title, loc="left", pad=10)
        ax.set_ylim(40, max(py_vals) * 3.5)
        ax.legend(loc="upper left", fontsize=8.5)

        for bars in (b1, b2, b3):
            for bar in bars:
                h = bar.get_height()
                ax.text(
                    bar.get_x() + bar.get_width() / 2,
                    h * 1.15,
                    fmt_us(h),
                    ha="center",
                    va="bottom",
                    fontsize=7.8,
                    fontweight="bold",
                    color=TEXT_DARK,
                )

    fig.text(0.5, 0.015, FOOTER, ha="center", fontsize=8.5, color=TEXT_MUTED)
    plt.tight_layout(rect=[0.01, 0.035, 0.99, 0.92])
    fig.savefig(CHARTS_DIR / "02_end_to_end_latency.png", dpi=300)
    plt.close(fig)


def chart_3_throughput_and_batch() -> None:
    base = load_json("baseline.json")["benchmarks"]
    fin = load_json("final_comparison.json")
    c4 = load_json("component4_render.json")

    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(15, 6.2), gridspec_kw={"width_ratios": [1.15, 1]})
    fig.suptitle(
        "Throughput & Multi-Core Batch Scaling (Breaking the Python GIL)",
        fontsize=16,
        fontweight="bold",
        color=TEXT_DARK,
        y=0.97,
    )
    fig.text(
        0.5,
        0.92,
        "Left: single-QR throughput (ops/sec, higher is better)  |  Right: 500-QR batch wall time (ms, lower is better)",
        ha="center",
        fontsize=10.5,
        color=TEXT_MUTED,
    )

    # Left panel: Throughput ops/sec for SVG & PNG
    style_ax(ax1, "y")
    labels = ["short_url_L\nSVG", "short_url_L\nPNG", "medium_json_M\nSVG", "max_byte_v40_L\nSVG"]
    keys = ["svg/short_url_L", "png/short_url_L", "svg/medium_json_M", "svg/max_byte_v40_L"]
    py_ops = [fin[k]["python"]["throughput_ops_sec"] for k in keys]
    rs_cls_ops = [fin[k]["rust"]["throughput_ops_sec"] for k in keys]
    rs_dir_ops = [c4[k]["rust"]["ops_sec"] for k in keys]

    x = np.arange(len(labels))
    w = 0.26
    b1 = ax1.bar(x - w, py_ops, width=w, label="Python `qrcode`", color=PY_COLOR, zorder=3)
    b2 = ax1.bar(x, rs_cls_ops, width=w, label="Rust `QRCode` class", color=RS_COLOR, zorder=3)
    b3 = ax1.bar(x + w, rs_dir_ops, width=w, label="Rust direct (`make_svg`/`make_png`)", color=RS_FAST, zorder=3)

    ax1.set_yscale("log")
    ax1.set_xticks(x)
    ax1.set_xticklabels(labels)
    ax1.set_ylabel("Throughput (QR codes / sec, log scale)")
    ax1.set_title("Single-Thread Throughput (QR/sec)", loc="left", pad=10)
    ax1.set_ylim(1, max(rs_dir_ops) * 3.5)
    ax1.legend(loc="upper right", fontsize=8.5)

    for bars in (b1, b2, b3):
        for bar in bars:
            h = bar.get_height()
            txt = f"{h:,.0f}" if h >= 10 else f"{h:.1f}"
            ax1.text(
                bar.get_x() + bar.get_width() / 2,
                h * 1.15,
                txt,
                ha="center",
                va="bottom",
                fontsize=8,
                fontweight="bold",
                color=TEXT_DARK,
            )

    # Right panel: Batch 500 QRs wall time (ms)
    style_ax(ax2, "x")
    batch_labels = [
        "Python 12-Thread\n(Matrix only, GIL-bound)",
        "Python Sequential\n(Matrix only)",
        "Rust `rayon` 12-Core\n(Full PNG, 500 codes)",
        "Rust 12-Thread Pool\n(`make_png`, GIL-free)",
        "Rust `rayon` 12-Core\n(Full SVG, 500 codes)",
    ]
    batch_ms = [
        base["batch_500_threads_12w/short_url_L"]["mean_us"] / 1e3,
        base["batch_500_seq/short_url_L"]["mean_us"] / 1e3,
        fin["batch_500_rayon_png"]["rust_rayon_png"]["mean_us"] / 1e3,
        c4["batch_500_png_12w"]["rust"]["mean_us"] / 1e3,
        fin["batch_500_rayon_svg"]["rust_rayon_svg"]["mean_us"] / 1e3,
    ]
    batch_colors = [PY_LIGHT, PY_COLOR, RS_COLOR, RS_FAST, ACCENT_GREEN]

    yb = np.arange(len(batch_labels))
    bars2 = ax2.barh(yb, batch_ms, height=0.55, color=batch_colors, zorder=3)
    ax2.set_yticks(yb)
    ax2.set_yticklabels(batch_labels)
    ax2.invert_yaxis()
    ax2.set_xlabel("Total Wall Time for 500 QR Codes (ms)")
    ax2.set_title("500-QR Batch Execution Time (ms)", loc="left", pad=10)
    ax2.set_xlim(0, max(batch_ms) * 1.28)

    for bar, ms in zip(bars2, batch_ms):
        ops = 500_000.0 / ms
        ax2.text(
            bar.get_width() + max(batch_ms) * 0.02,
            bar.get_y() + bar.get_height() / 2,
            f"{ms:.1f} ms ({ops:,.0f} QR/s)",
            va="center",
            ha="left",
            fontsize=8.8,
            fontweight="bold",
            color=TEXT_DARK,
        )

    fig.text(0.5, 0.015, FOOTER, ha="center", fontsize=8.5, color=TEXT_MUTED)
    plt.tight_layout(rect=[0.01, 0.045, 0.99, 0.89])
    fig.savefig(CHARTS_DIR / "03_throughput_and_batch_scaling.png", dpi=300)
    plt.close(fig)


def chart_4_memory_reduction() -> None:
    fin = load_json("final_comparison.json")

    cases = [
        ("short_url_L\nPNG", "png/short_url_L"),
        ("short_url_L\nSVG", "svg/short_url_L"),
        ("medium_json_M\nPNG", "png/medium_json_M"),
        ("medium_json_M\nSVG", "svg/medium_json_M"),
        ("max_byte_v40_L\nPNG", "png/max_byte_v40_L"),
        ("max_byte_v40_L\nSVG", "svg/max_byte_v40_L"),
    ]

    py_mem = [fin[k]["python"]["py_peak_alloc_kb"] for _, k in cases]
    rs_mem = [fin[k]["rust"]["py_peak_alloc_kb"] for _, k in cases]

    fig, ax = plt.subplots(figsize=(13.5, 6.0))
    style_ax(ax, "y")

    fig.suptitle(
        "Python Heap Peak Allocation (`tracemalloc` KB): `qrcode` vs `fast_qrcode`",
        fontsize=15.5,
        fontweight="bold",
        color=TEXT_DARK,
        y=0.97,
    )
    fig.text(
        0.5,
        0.915,
        "Lower is better — Rust performs encoding, masking, and PNG/SVG compression off the Python heap",
        ha="center",
        fontsize=10.5,
        color=TEXT_MUTED,
    )

    x = np.arange(len(cases))
    w = 0.34
    b1 = ax.bar(x - w / 2, py_mem, width=w, label="Pure Python (`qrcode`)", color=PY_COLOR, zorder=3)
    b2 = ax.bar(x + w / 2, rs_mem, width=w, label="Rust (`fast_qrcode`)", color=ACCENT_GREEN, zorder=3)

    ax.set_xticks(x)
    ax.set_xticklabels([c[0] for c in cases])
    ax.set_ylabel("Peak Python Heap Allocation (KB)")
    ax.set_ylim(0, max(py_mem) * 1.18)
    ax.legend(loc="upper left")

    for bar in b1:
        h = bar.get_height()
        ax.text(
            bar.get_x() + bar.get_width() / 2,
            h + max(py_mem) * 0.015,
            f"{h:,.1f} KB",
            ha="center",
            va="bottom",
            fontsize=8.5,
            fontweight="bold",
            color=TEXT_DARK,
        )
    for bar, py_v in zip(b2, py_mem):
        h = bar.get_height()
        red = (1.0 - h / py_v) * 100.0
        ax.text(
            bar.get_x() + bar.get_width() / 2,
            h + max(py_mem) * 0.015,
            f"{h:,.1f} KB\n(-{red:.0f}%)",
            ha="center",
            va="bottom",
            fontsize=8.2,
            fontweight="bold",
            color="#065F46",
        )

    fig.text(0.5, 0.015, FOOTER, ha="center", fontsize=8.5, color=TEXT_MUTED)
    plt.tight_layout(rect=[0.01, 0.045, 0.99, 0.89])
    fig.savefig(CHARTS_DIR / "04_python_memory_reduction.png", dpi=300)
    plt.close(fig)


def main() -> None:
    CHARTS_DIR.mkdir(parents=True, exist_ok=True)
    setup_style()
    chart_1_component_speedups()
    chart_2_end_to_end_latency()
    chart_3_throughput_and_batch()
    chart_4_memory_reduction()
    for p in sorted(CHARTS_DIR.glob("*.png")):
        print(f"Generated: {p} ({p.stat().st_size / 1024:.1f} KB)")


if __name__ == "__main__":
    main()
