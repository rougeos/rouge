#!/usr/bin/env bash
# The calibration of canvas.switch's UNJUDGED rule (tests/bench/switch_load.py) in its own
# headless session.   tests/bench/switch_load.sh [--levels 0,1,2,3,4,6] [--reps 2]   (from kit/)
set -euo pipefail
cd "$(dirname "$0")/../.."
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
# Throwaway (kit/t075-cal): no assistive client reading, as kit/t075-session makes the default.
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<false>'
timeout 3000 python3 tests/bench/switch_load.py "$@"
