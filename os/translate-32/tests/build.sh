#!/bin/sh
# build.sh FOLDER: compiles the test programs. CC32 and CC64 name the compilers.
set -e
here=$(cd "$(dirname "$0")" && pwd)
folder=$1
mkdir -p "$folder"
: "${CC32:=gcc -m32}" "${CC64:=gcc}"

# compile NAME FILE [OPTION...]
compile() {
    name=$1 file=$2
    shift 2
    $CC32 -O1 -Wall -Wno-format-truncation -pthread -o "$folder/$name" "$here/$file" "$@" -lm
}

$CC64 -O1 -Wall -o "$folder/refuse32" "$here/refuse32.c"
compile refused refused.c
compile cost cost.c
cp "$here/refused.txt" "$here/../registration" "$folder"
: >"$folder/names"
for source in "$here"/programs/*.c; do
    name=$(basename "$source" .c)
    compile "$name" "programs/$name.c"
    echo "$name" >>"$folder/names"
done
# Programs that need no loader, and that have one place in memory.
compile accounts-static programs/accounts.c -static
compile threads-static programs/threads.c -static
compile signals-fixed programs/signals.c -no-pie
printf '%s\n' accounts-static threads-static signals-fixed >>"$folder/names"
