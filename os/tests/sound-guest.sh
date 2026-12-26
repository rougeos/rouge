# Integrity G24 (task T1740): run by bash inside the test app
# com.rougeos.test.Sound, which has the sound permission and nothing else.
# It plays silence, records from the source g24-null, which the test makes,
# and asks the sound server for one thing more.
pactl info >/dev/null; echo "info=$?"
head -c 192000 /dev/zero | pacat --playback --raw; echo "play=$?"
pacat --record --raw --device=g24-null | head -c 19200 > /tmp/recorded; echo "recorded=$(wc -c < /tmp/recorded)"
[ -e /dev/snd ] && echo devices=yes || echo devices=no
asked=$(pactl load-module module-null-sink sink_name=g24-asked 2>&1); echo "load=$?"; echo "answer=$asked"
