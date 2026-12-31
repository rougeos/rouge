#!/bin/sh
# compare.sh PROGRAMS TRANSLATOR [NAME...]
#
# Runs each 32-bit test program twice, as the kernel runs such programs and through the translator under
# a filter that ends whoever makes a 32-bit request, and compares what they show. PROGRAMS is the folder
# that build.sh made.
#
# With REGISTER=1, for root, the kernel is told of the translator while the second one runs. Without it a
# program that starts itself again differs, because then nobody starts the translator for it.
#
# `runs` is run a third time, through the translator where the kernel may not be told which memory may
# run, as in a Flatpak sandbox.
programs=$1 translator=$2
shift 2
[ $# -gt 0 ] || set -- $(cat "$programs/names")
kernel=/proc/sys/fs/binfmt_misc
register() {
    [ -z "$REGISTER" ] || printf %s "$(sed "s|@TRANSLATOR@|$translator|" "$programs/registration")" >$kernel/register
}
unregister() {
    [ -z "$REGISTER" ] || echo -1 >$kernel/rouge-translate-32
}
work=$(mktemp -d) || exit 2
cd "$work" || exit 2
# File systems that some programs ask for by these names; only root can make them. What could not be made
# is shown as not compared.
mounted=
mount_at() {
    at=$work/mounts/$1
    shift
    mkdir -p "$at" && mount "$@" "$at" 2>/dev/null && mounted="$at $mounted"
}
unmount_all() {
    for at in $mounted; do umount "$at"; done
}
if [ "$(id -u)" = 0 ]; then
    # An ext file system without the hashes by which ext4 finds names.
    truncate -s 8M "$work/ext2"
    mke2fs -q -t ext2 -O ^dir_index "$work/ext2" 2>/dev/null && mount_at short -o loop "$work/ext2" &&
        touch mounts/short/a mounts/short/b mounts/short/c mounts/short/d mounts/short/e &&
        export SHORT_PLACES="$work/mounts/short"
    # An overlay of two file systems tells which one a file is from in the high bits of its number.
    mount_at lower -t tmpfs none && mount_at upper -t tmpfs none && mkdir mounts/upper/up mounts/upper/work &&
        touch mounts/lower/below-1 mounts/lower/below-2 mounts/upper/up/above &&
        mount_at large -t overlay -o "lowerdir=$work/mounts/lower,upperdir=$work/mounts/upper/up,workdir=$work/mounts/upper/work,xino=on" none &&
        export LARGE_NUMBERS="$work/mounts/large"
    mount_at noexec -t tmpfs -o noexec none && export NOEXEC_PLACE="$work/mounts/noexec"
    # A folder of an ext4 file system, seen through an overlay.
    mkdir -p under/only over scratch && touch under/only/a under/only/b under/only/c under/only/d under/only/e &&
        mount_at through -t overlay -o "lowerdir=$work/under,upperdir=$work/over,workdir=$work/scratch" none &&
        export BELOW_OVERLAY="$work/mounts/through/only"
fi
failed=0
no_result=0
# Whether the time limit ended it: by the words of the two kinds of timeout there are.
ran_out() {
    grep -q -x -e 'exit 124' -e 'exit 137' -e 'exit 143' "$1"
}
limit=${SECONDS_EACH:-60}
for name; do
    # Both run in a folder of the same name: a program may show how long its path is.
    rm -rf folder && mkdir folder
    (cd folder && timeout -k 5 $limit "$programs/$name" >../native.txt 2>&1; echo "exit $?" >>../native.txt)
    rm -rf folder && mkdir folder
    register
    (cd folder && timeout -k 5 $limit "$programs/refuse32" "$translator" "$programs/$name" >../translated.txt 2>&1; echo "exit $?" >>../translated.txt)
    unregister
    if [ "$name" = runs ] || [ "$name" = dyn-runs ]; then
        rm -rf folder && mkdir folder
        register
        (cd folder && REFUSE_PERSONALITY=1 timeout -k 5 $limit "$programs/refuse32" "$translator" "$programs/$name" >../refused.txt 2>&1; echo "exit $?" >>../refused.txt)
        unregister
        if ! cmp -s native.txt refused.txt; then
            echo "NOT THE SAME, personality refused: $name"
            diff native.txt refused.txt | head -${LINES_SHOWN:-60}
            failed=$((failed + 1))
        else
            echo "the same, personality refused: $name"
        fi
    fi
    if ran_out native.txt; then
        # Nothing to compare with, also when the other side ran out of time as well.
        echo "NO RESULT: $name (out of time as the kernel runs it)"
        no_result=$((no_result + 1))
        continue
    fi
    if cmp -s native.txt translated.txt; then
        echo "the same: $name ($(wc -l <native.txt) lines)"
    else
        echo "NOT THE SAME: $name"
        diff native.txt translated.txt | head -${LINES_SHOWN:-60}
        failed=$((failed + 1))
    fi
    # A device that this computer lacks was compared with nothing.
    sed -n 's/^.* here$/  not compared: &/p' native.txt
    # What does not hold when the kernel runs it, or stops half-way, is a fault of the test.
    grep -H -e ': NO$' -e '^exit 1[2-9][0-9]$' native.txt && failed=$((failed + 1))
done
cd / && unmount_all && rm -rf "$work"
echo "$failed failed, $no_result without a result"
[ $failed = 0 ] && [ $no_result = 0 ]
