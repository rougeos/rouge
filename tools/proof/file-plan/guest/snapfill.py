#!/usr/bin/env python3
"""Fill a directory with a desktop-like tree, or churn it.

  snapfill.py fill DIR SMALL PHOTOS BIG_GB   SMALL files of 0.2-32 KB in a source-like
                                              tree, PHOTOS files of 2-5 MB, one BIG_GB file
  snapfill.py churn DIR FRACTION BIG_MB      rewrite FRACTION of the small files, replace
                                              a few photos, overwrite BIG_MB in the big file
Deterministic (seeded) so runs can be repeated.
"""
import os, random, sys

def small_size(r):
    return max(200, min(32768, int(r.lognormvariate(8.3, 1.0))))

def fill(d, n_small, n_photos, big_gb):
    r = random.Random(1)
    blob = os.urandom(1 << 20)
    for i in range(n_small):
        sub = os.path.join(d, "src", f"m{i // 5000:02d}", f"p{(i // 100) % 50:02d}")
        if i % 100 == 0:
            os.makedirs(sub, exist_ok=True)
        s = small_size(r); o = r.randrange(0, len(blob) - s)
        with open(os.path.join(sub, f"f{i:06d}.txt"), "wb") as f:
            f.write(blob[o:o + s])
    pd = os.path.join(d, "photos"); os.makedirs(pd, exist_ok=True)
    for i in range(n_photos):
        with open(os.path.join(pd, f"img{i:05d}.jpg"), "wb") as f:
            f.write(os.urandom(r.randrange(2 << 20, 5 << 20)))
    if big_gb:
        with open(os.path.join(d, "big.img"), "wb") as f:
            for _ in range(int(big_gb * 1024)):
                f.write(blob)

def churn(d, frac, big_mb):
    r = random.Random()
    files = []
    for root, _, names in os.walk(os.path.join(d, "src")):
        files += [os.path.join(root, n) for n in names]
    for p in r.sample(files, max(1, int(len(files) * frac))):
        with open(p, "wb") as f:
            f.write(os.urandom(small_size(r)))
    pd = os.path.join(d, "photos")
    for n in r.sample(sorted(os.listdir(pd)), 2):
        with open(os.path.join(pd, n), "wb") as f:
            f.write(os.urandom(r.randrange(2 << 20, 5 << 20)))
    big = os.path.join(d, "big.img")
    if big_mb and os.path.exists(big):
        size = os.path.getsize(big)
        with open(big, "r+b") as f:
            for _ in range(big_mb):
                f.seek(r.randrange(0, size - (1 << 20)) & ~4095)
                f.write(os.urandom(1 << 20))

if __name__ == "__main__":
    if sys.argv[1] == "fill":
        fill(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), float(sys.argv[5]))
    else:
        churn(sys.argv[2], float(sys.argv[3]), int(sys.argv[4]))
