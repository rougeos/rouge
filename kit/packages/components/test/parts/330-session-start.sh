# The session's first windows against our compositor, pixman and gles: the painter and the
# development strip from a pieces folder, under NOTIFY_SOCKET; a window opened at READY=1 lies
# above the strip (T351). UNJUDGED without the compositor's binary, FAIL on main.
part session-start 2
run() { timeout 300 python3 packages/components/test/session_start.py; }
