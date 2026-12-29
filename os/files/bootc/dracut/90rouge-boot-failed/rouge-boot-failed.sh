#!/bin/sh
# Count a start that failed (T1540), before the computer restarts: give the
# entry the loader started a counter with one of three tries used, and write
# down what failed. Where it cannot be counted, a variable counts the
# restarts. One program for both places: the initramfs sources it as
# dracut-emergency's shutdown-emergency hook (rd.shell=0), and in the running
# system /usr/libexec/rouge/boot-failed runs it as /usr/libexec/rouge/count-failed.
# ROUGE_FAILED_WHERE: B, the running system, or C, no sign-in screen; else D,
# the initramfs.
# ROUGE_FAILED_UNIT: the unit that failed, where it is known.
# Status 0 asks for the restart, and nothing else does. Where no restarts can be
# counted it turns the computer off, and does not come back (4, in its test).
# The ROUGE_TEST_ variables are for its test (os/tests/rouge-update-unit.py).

rouge_boot_failed() {
    vars=${ROUGE_TEST_EFIVARS:-/sys/firmware/efi/efivars}
    loader=4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
    ours=4466e527-f888-45c4-be44-918f1fb07fb6
    console=${ROUGE_TEST_CONSOLE:-/dev/console}

    # What is done never waits for what is said: a line is written by a shell
    # of its own that nobody waits for (no program is needed for it), and
    # what the programs here would print to a terminal is dropped.
    [ ! -t 1 ] || exec >/dev/null
    [ ! -t 2 ] || exec 2>/dev/null
    say() { (echo "$1" >"$console") </dev/null >/dev/null 2>&1 & }
    say "This computer could not finish starting. Trying again."

    off() {
        say "This computer could not start. It turns itself off in 5 minutes."
        sleep "${ROUGE_TEST_WAIT:-300}"
        # Never back into a restart. Forced twice: at once, from here.
        while :; do
            ${ROUGE_TEST_POWEROFF:-poweroff -f -f}
            [ -z "${ROUGE_TEST_POWEROFF:-}" ] || return 0
            sleep 60
        done
    }
    # A loader variable's text (UTF-16 of ASCII, after 4 bytes of attributes).
    text() {
        [ -e "$vars/$1-$loader" ] && tail -c +5 "$vars/$1-$loader" | tr -d '\000'
    }
    # Counted only for a version of bootc's that systemd-boot started. What is
    # certainly something else (the installer's stick) restarts as before;
    # where it cannot be told, there is nothing to count restarts by.
    entry=$(text LoaderEntrySelected)
    case $entry in
        '' | */*)
            off
            return 4
            ;;
        bootc_*.conf) ;;
        *) return 0 ;;
    esac
    base=${entry%.conf}

    version=
    counted=
    seen=
    # Whether the loader counted this start, by its own word, and whether it left
    # a try. It moves the counter of a version without tries too (+0-4), which
    # only a default or a person starts: the variable counts then, or a default
    # would never end.
    moved=
    tries=
    case $(text LoaderBootCountPath) in
        '' | *+0-[!0-3]*.conf | *+0-[0-3][0-9]*.conf) ;;
        *+0-*) moved=yes ;;
        *) moved=yes tries=yes ;;
    esac
    where=${ROUGE_TEST_ESP:-/run/rouge-boot-failed}
    # The partition the boot image came from, which holds the entries too. Every
    # one of ours says it; the loader's own may be another system's (T1619).
    uuid=$(text StubDevicePartUUID | tr 'A-F' 'a-f')
    # A copy of this disk has the same ids, and the link below leads to either of
    # the two. So nothing is mounted unless one partition alone has this id.
    same=$(cat "${ROUGE_TEST_BLOCK:-/sys/class/block}"/*/uevent 2>/dev/null |
        while read -r line; do [ "$line" != "PARTUUID=$uuid" ] || printf x; done)
    if [ "$same" = x ] && { [ -n "${ROUGE_TEST_ESP:-}" ] || { mkdir -p "$where" &&
        mount -t vfat -o nodev,nosuid,noexec "/dev/disk/by-partuuid/$uuid" "$where"; }; }; then
        seen=yes
        entries=$where/loader/entries
        for f in "$entries/$base.conf" "$entries/$base+"*.conf; do
            [ -f "$f" ] || continue
            while read -r key value; do
                [ "$key" = version ] && version=$value
            done <"$f"
            if [ "$f" = "$entries/$base.conf" ]; then
                # Written out here: /boot may have the partition mounted too,
                # and then the umount below writes nothing. The folder after the
                # file system: only that tells the drive to write what it holds.
                tries=
                mv "$f" "$entries/$base+2-1.conf" && sync -f "$where" && sync "$entries" && counted=yes && tries=yes
            else
                # Where the loader could not rename the entry it starts it all
                # the same, and says nothing.
                counted=$moved
                case $f in "$entries/$base+"*-*.conf) ;; *) tries= ;; esac
            fi
            break
        done
        [ -n "${ROUGE_TEST_ESP:-}" ] || umount "$where"
    fi
    [ -n "$seen" ] || counted=$moved

    # NAME GUID TEXT [FORMAT]: a variable, in one write, attributes first.
    write() {
        var=$vars/$1-$2
        [ -e "$var" ] && chattr -i "$var" 2>/dev/null
        printf "\\007\\000\\000\\000${4:-%s}" "$3" 2>/dev/null >"$var"
    }
    # TEXT for the loader (UTF-16 of ASCII, ended by a NUL), as write takes it
    # with %b: a NUL in all its digits, or one that comes after it is taken in.
    wide() {
        name=
        rest=$1
        while [ -n "$rest" ]; do
            after=${rest#?}
            name="$name${rest%"$after"}\\0000"
            rest=$after
        done
        printf %s "$name\\0000\\0000"
    }
    # Where a person chose that Windows starts by itself (T2351), the next try
    # comes to this version before it, by its full name, while it has one left.
    # NAME: the loader's entry for a Windows, the first or one by its partition.
    is_windows() {
        h='[0-9a-f]'
        case $1 in auto-windows | auto-windows-$h$h$h$h$h$h$h$h) return 0 ;; esac
        return 1
    }
    if is_windows "$(text LoaderEntryDefault)" && ! is_windows "$(text LoaderEntryPreferred)"; then
        case $base in *[!A-Za-z0-9._-]*) tries= ;; esac
        if [ -n "$tries" ]; then
            write LoaderEntryPreferred "$loader" "$(wide "$base.conf")" %b
        elif [ -e "$vars/LoaderEntryPreferred-$loader" ]; then
            chattr -i "$vars/LoaderEntryPreferred-$loader" 2>/dev/null
            rm -f "$vars/LoaderEntryPreferred-$loader"
        fi
    fi
    case $version in *[!A-Za-z0-9._-]*) version= ;; esac
    unit=${ROUGE_FAILED_UNIT:-}
    case $unit in *[!A-Za-z0-9@._\\-]*) unit= ;; esac
    case ${ROUGE_FAILED_WHERE:-} in B | C) what=$ROUGE_FAILED_WHERE ;; *) what=D ;; esac
    what="$what $version"
    [ -n "$unit" ] && what="$what $(printf '%.80s' "$unit")"
    write RougeStartFailed "$ours" "$what"

    [ -n "$counted" ] && return 0
    n=0
    [ -e "$vars/RougeStartRetries-$ours" ] && n=$(tail -c +5 "$vars/RougeStartRetries-$ours")
    case $n in [0-9]) ;; *) n=0 ;; esac
    n=$((n + 1))
    [ "$n" -le 9 ] || n=9
    if write RougeStartRetries "$ours" "$n"; then
        [ "$n" -lt 3 ] && return 0
        # The screen, asked for once. Were it asked for again above that, a
        # screen that cannot run would mean restarts without end.
        if [ "$n" -eq 3 ]; then
            write LoaderEntryOneShot "$loader" "$(wide rouge-cannot-start.efi)" %b && return 0
        fi
    fi
    off
    return 4
}

# In a subshell: nothing of this reaches the script that sourced it.
(rouge_boot_failed)
