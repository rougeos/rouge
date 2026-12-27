#!/bin/sh
# The power modes around a sleep, by hand, on a real computer (T1620,
# os/docs/power-modes.md). Run as root from a shell that may stay open:
#
#     sh power-modes-sleep.sh [MODE] [SECONDS]
#
# Sets MODE (power-saver by default), suspends to memory and wakes by the
# clock after SECONDS (60), and prints what the processors and the platform
# profile read before and after. It puts the mode it found back.
# Before running it over the network: know that the computer wakes by its
# clock, and how to power it on from outside if it does not.
set -eu
mode=${1:-power-saver}
seconds=${2:-60}
name=org.freedesktop.UPower.PowerProfiles
path=/org/freedesktop/UPower/PowerProfiles

get() { busctl --system get-property $name $path $name ActiveProfile | cut -d'"' -f2; }
put() { busctl --system set-property $name $path $name ActiveProfile s "$1"; }

# Every value, and how many files hold it.
values() {
    echo "  mode: $(get)"
    for what in cpufreq/policy*/energy_performance_preference cpufreq/policy*/scaling_governor cpu*/power/energy_perf_bias; do
        files=$(cd /sys/devices/system/cpu && ls $what 2>/dev/null) || continue
        echo "  ${what##*/}: $(cd /sys/devices/system/cpu && cat $files | sort | uniq -c | tr '\n' ' ')"
    done
    for f in /sys/firmware/acpi/platform_profile /sys/class/platform-profile/*/profile; do
        [ -r "$f" ] && echo "  $f: $(cat "$f")"
    done
    return 0
}

was=$(get)
trap 'put "$was"' EXIT
put "$mode"
sleep 1
echo "before the sleep:"
values
# Through the login service, as every sleep of a person's is: it tells the
# power service. `rtcwake -m mem` alone would tell nobody.
slept=$(cat /sys/power/suspend_stats/success)
rtcwake -m no -s "$seconds"
systemctl suspend
end=$(($(date +%s) + seconds + 60))
while [ "$(cat /sys/power/suspend_stats/success)" = "$slept" ] && [ "$(date +%s)" -lt $end ]; do sleep 1; done
[ "$(cat /sys/power/suspend_stats/success)" != "$slept" ] || echo "IT DID NOT SLEEP"
sleep 10
echo "after the sleep:"
values
echo "the service since the sleep:"
journalctl -u rouge-power-modes --since "-$((seconds + 60))s" --no-pager -o cat | sed 's/^/  /'
