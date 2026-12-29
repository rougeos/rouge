"""A press in the shell that may open nothing, as on a row of an app's own menu (T2301; activation.md,
"Type-ahead"): the keyboard stays where it is, and the token is as good as another.

Seen here with the fault put back: the wait starts all the same."""
SECONDS = (2, 2)  # pixman and gles on a hosted runner, as the check prints them

KEY_A, ESCAPE = 30, 1


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: a press that may open nothing: {what} (T2301)")
    with hc.opening_desk(renderer, target, work, "row-token") as on:
        if on is None:
            return
        (a, ia), (b, ib) = on.opened(on.asked), on.opened(on.asked, "aa5533")
        state, keys = on.state, on.keys

        def row():
            """The person presses in the bar, which asks for a token for what may open nothing."""
            on.click(on.on_bar)
            on.desk("pointer")
            return on.desk("token last can-open-nothing").split()[-1]

        def is_front(i):
            return hc.wait_for(lambda: state() == ([i], [i]), 2) is not None and on.windows()[-1]["id"] == i

        was, n = state(), keys(b)
        old = row()
        now = state()
        on.key(KEY_A)
        say(was == now == ([ib], [ib]) and keys(b) == n + 1, f"what is typed reaches the window in front: {was}, {now}, keys {n} then {keys(b)}")
        a(f"activate {old}")
        a("pointer")
        say(state() == ([ib], [ib]), f"and ends the token, as any typing does: {state()}, not {ib}")
        t = row()
        a(f"activate {t}")
        say(is_front(ia), f"with nothing typed, the window that shows the token comes forward: {state()}, not {ia}")
        # (What the first case would see of a wait.)
        on.click(on.on_bar)
        on.token(on.desk)
        now, n = state(), keys(a)
        on.key(KEY_A)
        say(now == ([], []) and keys(a) == n, f"a press that opens an app waits for it as before: {now}, keys {n} then {keys(a)}")
        on.key(ESCAPE)
        say(is_front(ia), f"until Escape: {state()}")
