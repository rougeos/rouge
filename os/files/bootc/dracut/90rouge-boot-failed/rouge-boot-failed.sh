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
# It ends with status 4 where it turned the computer off.
# The ROUGE_TEST_ variables are for its test (rouge-update self-test).

rouge_boot_failed() {
    vars=${ROUGE_TEST_EFIVARS:-/sys/firmware/efi/efivars}
    loader=4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
    ours=4466e527-f888-45c4-be44-918f1fb07fb6
    console=${ROUGE_TEST_CONSOLE:-/dev/console}

    echo "This computer could not finish starting. Trying again." 2>/dev/null >"$console"

    # A loader variable's text (UTF-16 of ASCII, after 4 bytes of attributes).
    text() {
        [ -e "$vars/$1-$loader" ] && tail -c +5 "$vars/$1-$loader" | tr -d '\000'
    }
    # Only for a version of bootc's that systemd-boot started: not the
    # installer's stick, not another system.
    entry=$(text LoaderEntrySelected)
    case $entry in
        */*) return 0 ;;
        bootc_*.conf) ;;
        *) return 0 ;;
    esac
    base=${entry%.conf}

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
                # Written out here: /boot may have the partition mounted too,
                # and then the umount below writes nothing.
                mv "$f" "$entries/$base+2-1.conf" && sync && counted=yes
            else
                # The loader counted this start itself.
                counted=yes
            fi
            break
        done
        [ -n "${ROUGE_TEST_ESP:-}" ] || umount "$where"
    fi

    # NAME GUID TEXT [FORMAT]: a variable, in one write, attributes first.
    write() {
        var=$vars/$1-$2
        [ -e "$var" ] && chattr -i "$var" 2>/dev/null
        printf "\\007\\000\\000\\000${4:-%s}" "$3" 2>/dev/null >"$var"
    }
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
        # "rouge-cannot-start.efi" in UTF-16.
        name=
        rest=rouge-cannot-start.efi
        while [ -n "$rest" ]; do
            after=${rest#?}
            name="$name${rest%"$after"}\\000"
            rest=$after
        done
        write LoaderEntryOneShot "$loader" "$name\\000\\000" %b && return 0
    fi
    # No count can be kept: off, not restarts without end. Forced twice, so
    # that it does not return into the restart.
    echo "This computer could not start. It turns itself off in 5 minutes." 2>/dev/null >"$console"
    sleep "${ROUGE_TEST_WAIT:-300}"
    ${ROUGE_TEST_POWEROFF:-poweroff -f -f}
    return 4
}

# In a subshell: nothing of this reaches the script that sourced it.
(rouge_boot_failed)
