"""The pixels of a picture the compositor made (compositor.ask, "picture")."""
from png import packed


def png_rows(data, count=None):
    """The rows of bytes of one of the compositor's own PNGs, four a pixel: all, or the first `count`."""
    return packed(data, count)[2]


def pixel(rows, x, y):
    return tuple(rows[y][x * 4:x * 4 + 3])


def near(a, b, tol=3):
    return all(abs(p - q) <= tol for p, q in zip(a, b))
