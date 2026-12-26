#!/bin/sh
# Sourced by dracut-emergency (rd.shell=0) just before it restarts a start
# that failed in the initrd (T1540). Count this version's try: give the entry
# the loader started a counter with one of three tries used, as
# `rouge-update boot failed` does in the running system, and write down what
# failed. Where it cannot be counted, a variable counts the restarts.
# The ROUGE_TEST_ variables are for its test (rouge-update self-test).

rouge_boot_failed() {
    vars=${ROUGE_TEST_EFIVARS:-/sys/firmware/efi/efivars}
    loader=4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
    ours=4466e527-f888-45c4-be44-918f1fb07fb6

    # A loader variable's text (UTF-16 of ASCII, after 4 bytes of attributes).
    text() {
        [ -e "$vars/$1-$loader" ] && tail -c +5 "$vars/$1-$loader" | tr -d '\000'
    }
    # Only for a version of bootc's that systemd-boot started: not the
    # installer's stick, not another system.
    entry=$(text LoaderEntrySelected)
    case $entry in
        bootc_*.conf) ;;
        *) return 0 ;;
    esac
    case $entry in */*) return 0 ;; esac
    base=${entry%.conf}

    echo "This computer could not finish starting. Trying again." >"${ROUGE_TEST_CONSOLE:-/dev/console}"

    version=
    counted=
    where=${ROUGE_TEST_ESP:-/run/rouge-boot-failed}
    uuid=$(text LoaderDevicePartUUID | tr 'A-F' 'a-f')
    if [ -n "${ROUGE_TEST_ESP:-}" ] || { [ -n "$uuid" ] && mkdir -p "$where" &&
        mount -t vfat -o nodev,nosuid,noexec "/dev/disk/by-partuuid/$uuid" "$where"; }; then
        entries=$where/loader/entries
        for f in "$entries/$base.conf" "$entries/$base+"*.conf; do
            [ -f "$f" ] || continue
            while read -r key value; do
                [ "$key" = version ] && version=$value
            done <"$f"
            if [ "$f" = "$entries/$base.conf" ]; then
                mv "$f" "$entries/$base+2-1.conf" && counted=yes
            else
                # The loader counted this start itself.
                counted=yes
            fi
            break
        done
        [ -n "${ROUGE_TEST_ESP:-}" ] || umount "$where"
    fi

    write() {
        var=$vars/$1-$2
        [ -e "$var" ] && chattr -i "$var" 2>/dev/null
        # One write, attributes first.
        printf "\007\000\000\000$3" >"$var"
    }
    case $version in *[!A-Za-z0-9._-]*) version= ;; esac
    write RougeStartFailed "$ours" "D $version"

    [ -n "$counted" ] && return 0
    n=0
    [ -e "$vars/RougeStartRetries-$ours" ] && n=$(tail -c +5 "$vars/RougeStartRetries-$ours")
    case $n in [0-9]) ;; *) n=0 ;; esac
    n=$((n + 1))
    [ "$n" -le 9 ] || n=9
    if write RougeStartRetries "$ours" "$n"; then
        [ "$n" -lt 3 ] && return 0
        # "rouge-cannot-start.conf" in UTF-16.
        name=
        rest=rouge-cannot-start.conf
        while [ -n "$rest" ]; do
            tail_=${rest#?}
            name="$name${rest%"$tail_"}\\000"
            rest=$tail_
        done
        write LoaderEntryOneShot "$loader" "$name\000\000" && return 0
    fi
    # No count can be kept: off, not restarts without end.
    echo "This computer could not start. It turns itself off in 5 minutes." >"${ROUGE_TEST_CONSOLE:-/dev/console}"
    sleep "${ROUGE_TEST_WAIT:-300}"
    ${ROUGE_TEST_POWEROFF:-poweroff -f}
}

# In a subshell: nothing of this reaches the script that sourced it.
(rouge_boot_failed)
