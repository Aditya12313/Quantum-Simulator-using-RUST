import argparse
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
import seaborn as sns


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Generate publication-quality bar plots from quantum measurement CSV data."
    )
    parser.add_argument(
        "input",
        help="CSV file path, file stem, or name under data/ (for example: bell or data/bell.csv)",
    )
    parser.add_argument(
        "--mode",
        choices=["counts", "probabilities"],
        default="counts",
        help="Plot counts or normalized probabilities.",
    )
    parser.add_argument(
        "--data-dir",
        default="data",
        help="Default directory used when input is provided as a filename or stem.",
    )
    parser.add_argument(
        "--output-dir",
        default="graphs",
        help="Directory where output image will be written.",
    )
    parser.add_argument(
        "--title",
        default=None,
        help="Optional custom title (defaults to input stem).",
    )
    parser.add_argument(
        "--dpi",
        type=int,
        default=300,
        help="Output image DPI (default: 300).",
    )
    return parser.parse_args()


def resolve_input_csv(input_arg: str, data_dir: str) -> Path:
    candidate = Path(input_arg)
    if candidate.is_file():
        return candidate

    candidate_with_ext = candidate if candidate.suffix == ".csv" else candidate.with_suffix(".csv")
    if candidate_with_ext.is_file():
        return candidate_with_ext

    data_candidate = Path(data_dir) / candidate_with_ext.name
    if data_candidate.is_file():
        return data_candidate

    raise FileNotFoundError(
        f"Could not find CSV file for input '{input_arg}'. Checked: "
        f"{candidate}, {candidate_with_ext}, and {data_candidate}."
    )


def parse_state_to_index(state: str) -> int:
    token = str(state).strip()
    if not token:
        raise ValueError("Encountered an empty state label in CSV.")

    if token.startswith("0b"):
        return int(token, 2)

    if all(ch in "01" for ch in token):
        return int(token, 2)

    return int(token, 10)


def infer_qubit_count(states: pd.Series, max_index: int) -> int:
    max_binary_len = 1
    for raw in states:
        token = str(raw).strip()
        if token.startswith("0b"):
            max_binary_len = max(max_binary_len, len(token) - 2)
        elif all(ch in "01" for ch in token):
            max_binary_len = max(max_binary_len, len(token))

    max_index_bits = max(1, max_index.bit_length())
    return max(max_binary_len, max_index_bits)


def load_and_expand_states(csv_path: Path) -> pd.DataFrame:
    df = pd.read_csv(csv_path)
    required_cols = {"state", "count"}
    missing = required_cols - set(df.columns)
    if missing:
        raise ValueError(f"CSV is missing required columns: {sorted(missing)}")

    df = df.copy()
    df["state"] = df["state"].astype(str).str.strip()
    df["count"] = pd.to_numeric(df["count"], errors="coerce").fillna(0)
    df["state_index"] = df["state"].apply(parse_state_to_index)

    counts_by_state = (
        df.groupby("state_index", as_index=False)["count"]
        .sum()
        .sort_values("state_index")
    )

    max_index = int(counts_by_state["state_index"].max()) if not counts_by_state.empty else 0
    num_qubits = infer_qubit_count(df["state"], max_index)
    num_states = 2 ** num_qubits

    full_states = pd.DataFrame({"state_index": np.arange(num_states, dtype=int)})
    full_states = full_states.merge(counts_by_state, on="state_index", how="left")
    full_states["count"] = full_states["count"].fillna(0)
    full_states["state"] = full_states["state_index"].apply(
        lambda idx: format(int(idx), f"0{num_qubits}b")
    )

    return full_states[["state", "state_index", "count"]]


def figure_size_for_states(num_states: int) -> tuple[float, float]:
    width = max(6.0, min(24.0, 3.0 + 0.45 * num_states))
    height = 4.2 if num_states <= 32 else 4.8
    return width, height


def create_plot(df: pd.DataFrame, mode: str, title: str, output_path: Path, dpi: int) -> None:
    num_states = len(df)
    total_count = float(df["count"].sum())

    if mode == "probabilities":
        y = (df["count"] / total_count) if total_count > 0 else pd.Series(np.zeros(num_states))
        ylabel = "Probability"
    else:
        y = df["count"]
        ylabel = "Counts"

    sns.set_theme(style="whitegrid", context="paper", font_scale=1.25)
    fig, ax = plt.subplots(figsize=figure_size_for_states(num_states))

    x = np.arange(num_states)
    bar_width = 0.55
    bars = ax.bar(
        x,
        y,
        width=bar_width,
        color="#4C72B0",
        edgecolor="#2F4E79",
        linewidth=0.7,
        zorder=3,
    )

    # Force categorical spacing so 1-2 states do not produce stretched bars.
    ax.set_xlim(-0.8, max(0.8, num_states - 0.2))

    rotation = 45 if num_states > 16 else 0
    ax.set_xticks(x)
    ax.set_xticklabels(df["state"], rotation=rotation, ha="right" if rotation else "center")

    y_max = float(np.max(y)) if len(y) else 0.0
    if y_max <= 0:
        y_top = 1.0
    elif mode == "probabilities":
        y_top = min(1.05, y_max * 1.18)
    else:
        y_top = y_max * 1.18
    ax.set_ylim(0, y_top)

    for rect, value in zip(bars, y):
        numeric_value = float(value)
        if numeric_value <= 0:
            continue

        label = f"{int(round(numeric_value))}" if mode == "counts" else f"{numeric_value:.3f}"
        ax.text(
            rect.get_x() + rect.get_width() / 2.0,
            rect.get_height() + y_top * 0.015,
            label,
            ha="center",
            va="bottom",
            fontsize=8,
        )

    ax.set_xlabel("Basis state")
    ax.set_ylabel(ylabel)
    ax.set_title(title, fontweight="bold")
    ax.grid(axis="y", linestyle="--", linewidth=0.6, alpha=0.7, zorder=0)
    ax.spines["top"].set_visible(False)
    ax.spines["right"].set_visible(False)

    plt.tight_layout()
    fig.savefig(output_path, dpi=dpi, bbox_inches="tight")
    plt.close(fig)


def main() -> None:
    args = parse_args()
    csv_path = resolve_input_csv(args.input, args.data_dir)

    output_dir = Path(args.output_dir)
    output_dir.mkdir(parents=True, exist_ok=True)

    df = load_and_expand_states(csv_path)

    title = args.title if args.title else csv_path.stem
    suffix = "" if args.mode == "counts" else "_probabilities"
    output_path = output_dir / f"{csv_path.stem}{suffix}.png"

    create_plot(df=df, mode=args.mode, title=title, output_path=output_path, dpi=args.dpi)
    print(f"Graph saved to {output_path}")


if __name__ == "__main__":
    main()