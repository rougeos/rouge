"""What a position is to the session manager's tool on an output of no sound card, as the checks'
stand-in output is: the tool takes the cube root of the gain, and the gain of a position is macOS's
curve over the range of a Mac's speakers (../../helper/src/loudness.rs; T2922)."""


def figure(position):
    """The argument of `wpctl set-volume` for a position of 0 to 1, as the helper writes it."""
    gain = 10 ** (-63.5 * (1 - position ** 0.5) / 20) if 0 < position < 1 else position ** 3
    return f"{gain ** (1 / 3):.6f}"
