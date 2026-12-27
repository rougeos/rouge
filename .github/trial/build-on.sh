#!/bin/bash
# Is a container built on the published image, with Podman and with Docker?
# Status 1 if either cannot.
I=ghcr.io/rougeos/rouge-dev:latest bad=0
df -h / | tail -1
mkdir -p c; printf 'FROM %s\nRUN echo built-on-it > /usr/share/built-on-it\n' "$I" > c/Containerfile
for t in podman docker; do
  echo "== $($t --version 2>&1 | head -1)"
  s=$(date +%s)
  $t build -t t1571 -f c/Containerfile c > $t.log 2>&1; r=$?
  tail -5 $t.log | cut -c1-300
  echo "$t build: rc $r, $(( $(date +%s)-s )) s"
  out=$($t run --rm --entrypoint /usr/bin/cat t1571 /usr/share/built-on-it 2>&1); q=$?
  echo "$t run: rc $q, says: $out"
  [ "$r" = 0 ] && [ "$q" = 0 ] && [ "$out" = built-on-it ] || bad=1
  $t rmi -f t1571 >/dev/null 2>&1
done
echo "verdict: $bad"; exit $bad
