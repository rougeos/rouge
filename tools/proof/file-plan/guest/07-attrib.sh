#!/usr/bin/env bash
# Guest, spec 09 step 5 (scaled): can one fanotify mark name the writer of each change?
# envd stand-in: fanwatch.py as root with a filesystem mark on the btrfs top level
# of the user's LUKS image. Writers, each in its own cgroup and its own directory:
#   host    a process of the user in a systemd scope
#   app     a "Flatpak-like" process in an app-flatpak-<id>-<n>.scope
#   ctr     a rootless Podman container (--userns=keep-id), ~/user bind-mounted
#   ctrauto a rootful Podman container started by root (as envd would) with
#           --userns=auto and an idmapped mount of user/ taken from the raw btrfs
#           view (rootless --userns=auto cannot reach ~/user at all, step 6)
# Each does N operations: short-lived `sh -c 'echo x > f'`, mmap writes, renames, deletes.
#   07-attrib.sh USER PW FSROOT N [--limited] [--slow]
set -uo pipefail
u=$1; pw=$2; FSROOT=$3; N=${4:-2000}; LIM=${5:-}
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/07-attrib.log") 2>&1
H=/home/$u; W=$H/user/attrib
rm -rf $W; mkdir -p $W/{host,app,ctr,ctrauto}; chown -R $u:$u $W; chmod -R 777 $W
uss() { sshpass -p "$pw" ssh -o StrictHostKeyChecking=no -o PubkeyAuthentication=no \
        -o PreferredAuthentications=password,keyboard-interactive "$u@localhost" "$@"; }
cat > /tmp/writer.sh <<'EOF'
#!/bin/sh
# writer.sh DIR N : N operations of mixed kinds; records its cgroup and cgroup id first
d=$1; n=$2; cg=$(cut -d: -f3 /proc/self/cgroup)
echo "$cg" > $d/.cgroup
stat -c %i "/sys/fs/cgroup$cg" > $d/.cgid 2>/dev/null || stat -c %i /sys/fs/cgroup > $d/.cgid
i=0
while [ $i -lt $n ]; do
  case $((i % 4)) in
    0) sh -c "echo x > $d/s$i" ;;
    1) python3 -c "import mmap,os;f=os.open('$d/m$i',os.O_RDWR|os.O_CREAT,0o644);os.ftruncate(f,4096);m=mmap.mmap(f,4096);m[0:2]=b'hi';m.flush();m.close();os.close(f)" 2>/dev/null || sh -c "printf hi > $d/m$i" ;;
    2) echo y > $d/r$i; mv $d/r$i $d/R$i ;;
    3) echo z > $d/d$i; rm -f $d/d$i ;;
  esac
  i=$((i+1))
done
EOF
chmod 755 /tmp/writer.sh
python3 -I /opt/proof/fanwatch.py watch "$FSROOT" /tmp/fan.tsv $LIM ${6:-} & FW=$!
sleep 2
t0=$(date +%s)
systemd-run --quiet --scope --unit=proof-host-writer-$$ --uid=$u --gid=$u /tmp/writer.sh $W/host $N & P1=$!
systemd-run --quiet --scope --unit=app-flatpak-org.proof.Writer-$$ --uid=$u --gid=$u /tmp/writer.sh $W/app $N & P2=$!
uss "podman run --rm --userns=keep-id -v $H/user:$H/user -v /tmp/writer.sh:/w.sh:ro localhost/proof-flatpak sh /w.sh $W/ctr $N" & P3=$!
podman run --rm --userns=auto --user $(id -u $u):$(id -g $u) \
  --mount "type=bind,src=$FSROOT/$u/user,dst=$H/user,idmap=uids=@65534-$(id -u $u)-1;gids=@65534-$(id -g $u)-1" \
  -v /tmp/writer.sh:/w.sh:ro registry.fedoraproject.org/fedora:45 sh /w.sh $W/ctrauto $N & P4=$!
wait $P1 $P2 $P3 $P4
echo "writers done in $(( $(date +%s)-t0 )) s"
sleep 3; kill -TERM $FW; wait $FW
for w in host app ctr ctrauto; do echo "$w: cgroup $(cat $W/$w/.cgroup 2>/dev/null) id $(cat $W/$w/.cgid 2>/dev/null) files $(ls $W/$w | wc -l)"; done
python3 -I /opt/proof/attrib_report.py "$W" /tmp/fan.tsv
