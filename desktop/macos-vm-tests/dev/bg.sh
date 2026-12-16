#!/bin/sh
# In the macOS test VM: bg LOG CMD... runs CMD detached in its own session, output to LOG, so it
# survives the rex block that started it being closed.
log=$1; shift
nohup /usr/bin/perl -MPOSIX -e 'POSIX::setsid(); exec @ARGV or die' "$@" > "$log" 2>&1 < /dev/null &
sleep 1; echo "started $!"
