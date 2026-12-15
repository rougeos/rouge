#!/usr/bin/env bash
# Debug aid: start a command, wait S seconds, then print each thread's CPU (ms) over 3 seconds
# and the main thread's kernel stack sample (wchan). Inside a session (opt/dev/try.sh style).
#   opt/dev/threadcpu.sh S cmd...
s=$1; shift
"$@" >/dev/null 2>&1 &
pid=$!
sleep "$s"
snap() { for t in /proc/$pid/task/*; do echo "$(cat $t/comm) $(awk '{print $14+$15}' $t/stat)"; done | sort; }
a=$(snap); sleep 3; b=$(snap)
join <(echo "$a") <(echo "$b") 2>/dev/null | awk '{d=($3-$2)*10; if (d>0) print $1, d " ms"}'
echo "main wchan: $(cat /proc/$pid/wchan)"
kill $pid
