"""How often a check that repeats itself does so (T1394): every round on main, on a joint branch and on
a branch that changes what the checks with rounds judge (`full` in .github/workflows/kit.yml's plan) or says
[full] in its head commit; fewer on any other branch, whose run says so with KIT_FEWER_ROUNDS=1. By hand,
every round."""
import os

FEWER = os.environ.get("KIT_FEWER_ROUNDS") == "1"


class Rounds:
    """`rounds.n` to make, and `said`, for the line that judges them: "20", or "10 of 20"."""

    def __init__(self, every, fewer):
        self.n = min(fewer, every) if FEWER else every
        self.said = f"{self.n} of {every}" if self.n < every else str(self.n)
