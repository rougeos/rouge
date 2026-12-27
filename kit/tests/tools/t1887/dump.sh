#!/bin/bash
# T1887: the text of a dying process's stacks. Arguments: pid, the faulting thread, the handler's line.
export PATH=/usr/bin:/bin # the app's own may hold nothing (the no-git lane)
G=$T1887_GDB_ROOT
out=$T1887_CRASHES/crash-$1.txt
{
  echo "$3"
  echo "threads:"; for t in /proc/$1/task/*; do echo "  ${t##*/} $(cat $t/comm)"; done
  LD_LIBRARY_PATH=$G/usr/lib64 timeout 150 $G/run -nx -batch --data-directory=$G/usr/share/gdb \
    -iex 'set auto-load off' -iex 'set debuginfod enabled off' -p $1 \
    -ex "thread find $2" -ex 'thread apply all bt' \
    -ex "echo \n=== libraries\n" -ex 'info sharedlibrary'
  echo "=== maps"; cat /proc/$1/maps
} > "$out" 2>&1
