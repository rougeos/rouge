#!/bin/sh
# build.sh FOLDER: compiles the test programs. CC32 and CC64 name the compilers.
set -e
here=$(cd "$(dirname "$0")" && pwd)
folder=$1
mkdir -p "$folder"
: "${CC32:=gcc -m32}" "${CC64:=gcc}"

# The programs pass wrong sizes on purpose, which some distributions' compilers check unless told otherwise;
# and some leave out the larger registers.
options="-O1 -msse2 -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0 -Wall -Wno-format-truncation -Wno-unused-result -Wno-stringop-overflow -Wno-stringop-overread"

# compile NAME FILE [OPTION...]
compile() {
    name=$1 file=$2
    shift 2
    $CC32 $options -pthread -o "$folder/$name" "$here/$file" "$@" -lm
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
compile gaps-fixed gaps.c -static -no-pie -Wl,--section-start=.far=0x30000000
printf '%s\n' accounts-static threads-static signals-fixed gaps-fixed >>"$folder/names"
