#!/usr/bin/env bash
# Stop everything this spike starts in the machine: test and bench sessions, apps, portals.
here=$(cd "$(dirname "$0")" && pwd)
"$here/session.sh" stop 2>/dev/null
"$here/../../bench/session.sh" stop 2>/dev/null
for p in $(pgrep -f '/(gtk-rs-[a-z]+|gtk-min|vinput)( |$)') $(pgrep -x xdg-desktop-por) $(pgrep -x xdg-document-po) $(pgrep -x xdg-permission-) $(pgrep -x fcitx5); do
  kill "$p" 2>/dev/null
done
fusermount3 -u /tmp/bench-session/xdg/doc 2>/dev/null
rm -rf /tmp/bench-session
true
