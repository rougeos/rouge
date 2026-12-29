import math, random, struct, sys, wave
there = sys.argv[1]
r = random.Random(2408)
words = [bytes(r.choices(b"abcdefghijklmnopqrstuvwxyz", k=r.randint(2, 9))) for _ in range(3000)]
with open(f"{there}/text", "wb") as f:
    size = 0
    while size < 24 << 20:
        line = b" ".join(r.choices(words, k=11)) + b"\n"
        size += f.write(line)
with wave.open(f"{there}/tone.wav", "wb") as w:
    w.setparams((2, 2, 44100, 0, "NONE", ""))
    w.writeframes(b"".join(struct.pack("<hh", int(9000 * math.sin(i / 17)) + r.randint(-500, 500),
                                       int(9000 * math.sin(i / 23))) for i in range(44100 * 40)))
