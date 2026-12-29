#!/bin/sh
# refused.sh PROGRAMS TRANSLATOR: what the translator answers to requests that it does not translate, and
# what it tells the journal of them, against refused.txt. For root, in a /run of its own.
[ -n "$APART" ] || APART=1 exec unshare -m sh "$0" "$@"
mount -t tmpfs none /run || exit 1
"$1/refuse32" "$2" "$1/refused" 2>&1 | diff "$1/refused.txt" - && echo "refused requests: as expected"
