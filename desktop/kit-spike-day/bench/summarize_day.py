#!/usr/bin/env python3
"""desktop/bench/summarize.py, unchanged, pointed at Day's results:
results/bench/summary.md and results/bench/libs.txt."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "bench"))
import summarize  # noqa: E402

summarize.RES = os.path.join(HERE, "..", "results", "bench")
summarize.APPS = [
    ("gtk-min", "GTK 4 (C, Cairo) minimal: reference, same run"),
    ("day-min", "Day minimal (GTK 4 + libadwaita, Cairo)"),
    ("day-tasks", "Day task list (GTK 4 + libadwaita, Cairo)"),
]
summarize.main()
