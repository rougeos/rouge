# Integrity G24 (task T1740): run by bash inside the test app
# org.rouge.Test.Sound, which has the sound permission and nothing else.
# It plays silence and asks the sound server for one thing more. What it records
# is a run of its own (G24_RECORD in integrity_session.py). The app's runtime has
# only a few programs (flatpak-repo.sh): head is here, tr and grep are not.
pactl info >/dev/null; echo "info=$?"
head -c 192000 /dev/zero | pacat --playback --raw; echo "play=$?"
[ -e /dev/snd ] && echo devices=yes || echo devices=no
asked=$(pactl load-module module-null-sink sink_name=g24-asked 2>&1); echo "load=$?"; echo "answer=$asked"
