"""The lines a run says. One `CHECK pass|FAIL|SKIP name | detail` a check; the password is in none."""
import json
import sys

COUNTS = {"pass": 0, "FAIL": 0, "SKIP": 0}


class Scrub:
    secrets = []

    def __init__(self, to):
        self.to = to

    def write(self, text):
        for s in self.secrets:
            text = text.replace(s, "***")
        try:
            return self.to.write(text)
        except OSError:  # the caller is gone; the run still has to end in order
            return 0

    def flush(self):
        try:
            self.to.flush()
        except OSError:
            pass


sys.stdout, sys.stderr = Scrub(sys.stdout), Scrub(sys.stderr)


def line(word, name, detail=""):
    text = detail if isinstance(detail, str) else json.dumps(detail, ensure_ascii=False, default=str)
    print(f"{word} {name} | {text[:900]}".replace("\n", " "), flush=True)


def check(name, good, detail=""):
    word = "pass" if good else "FAIL"
    COUNTS[word] += 1
    line("CHECK " + word, name, detail)
    return bool(good)


def skip(name, why):
    COUNTS["SKIP"] += 1
    line("CHECK SKIP", name, why)


def fact(name, value):
    line("FACT", name, value)


def say(*words):
    print("note:", *words, flush=True)


def hide(secret):
    Scrub.secrets.append(secret)
