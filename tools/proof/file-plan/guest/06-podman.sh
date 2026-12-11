#!/usr/bin/env bash
# Guest, step 6: rootless Podman as a homed user, storage inside the user's folder,
# ~/user mounted at the same path; then bubblewrap and Flatpak inside the container.
#   06-podman.sh prep U          root: subordinate IDs for the homed user
#   06-podman.sh run U PW        user session: storage, mounts, ownership, bwrap, flatpak
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/06-podman.log") 2>&1
uss() { local u=$1 pw=$2; shift 2; sshpass -p "$pw" ssh -o StrictHostKeyChecking=no -o PubkeyAuthentication=no \
        -o PreferredAuthentications=password,keyboard-interactive "$u@localhost" "$@"; }
case "$1" in
prep)
  u=$2
  # homed users get no /etc/subuid entry; the design derives ranges from the UID each boot.
  uid=$(id -u $u); start=$(( 1000000 + (uid % 1000) * 1048576 ))
  sed -i "/^$u:/d" /etc/subuid /etc/subgid
  echo "$u:$start:1048576" >> /etc/subuid; echo "$u:$start:1048576" >> /etc/subgid
  grep $u /etc/subuid
  ;;
run)
  u=$2; pw=$3
  uss "$u" "$pw" bash -s <<'EOS'
set -x
AM=$HOME/apps/agent-manager; mkdir -p $AM/containers/storage $AM/envs/e1/home $XDG_CONFIG_HOME/containers
cat > $XDG_CONFIG_HOME/containers/storage.conf <<EOF
[storage]
driver = "overlay"
graphroot = "$AM/containers/storage"
EOF
podman system migrate >/dev/null 2>&1
podman info --format 'graphroot={{.Store.GraphRoot}} runroot={{.Store.RunRoot}} driver={{.Store.GraphDriverName}} native-overlay={{index .Store.GraphStatus "Native Overlay Diff"}} cgroup={{.Host.CgroupManager}}'
time podman pull -q registry.fedoraproject.org/fedora:45
ls -la ~
set +x
echo "== mounts of ~/user at the same path: who owns what the container writes?"
for mode in "--userns=keep-id" "--userns=auto" "--userns=auto:size=65536 -v $HOME/user:$HOME/user:idmap" ; do
  v="-v $HOME/user:$HOME/user"; case "$mode" in *idmap*) v="";; esac
  echo "-- $mode"
  podman run --rm $mode $v -w $HOME/user registry.fedoraproject.org/fedora:45 \
    sh -c "id -u; touch made-by-container-$RANDOM && echo write-ok; ls -ln $HOME/user | head -5" 2>&1 | tail -6
done
ls -ln ~/user
echo "== bubblewrap inside the container"
cat > /tmp/ctr-flatpak.sh <<'EOF'
bwrap --version
echo "-- bwrap with fresh /proc:"; bwrap --ro-bind / / --dev /dev --proc /proc --unshare-pid true && echo BWRAP-PROC-OK
echo "-- bwrap without /proc:"; bwrap --ro-bind / / --dev /dev true && echo BWRAP-NOPROC-OK
echo "-- flatpak run from the user's installation, read-only:"
export FLATPAK_USER_DIR=/flatpak-ro XDG_DATA_HOME=/envhome/.local/share HOME=/envhome
mkdir -p /envhome && cd /envhome
flatpak --user list 2>&1 | head
flatpak run --command=sh org.gnome.Calculator -c 'echo FLATPAK-RUN-OK; ls -a ~; grep -c . /proc/self/mountinfo' 2>&1 | tail -5
EOF
podman image exists localhost/proof-flatpak || {
  podman run --name pf registry.fedoraproject.org/fedora:45 sh -c 'dnf -y -q install bubblewrap flatpak >/dev/null 2>&1' && podman commit -q pf localhost/proof-flatpak && podman rm pf >/dev/null; }
for opts in "" \
  "--security-opt seccomp=unconfined" \
  "--security-opt seccomp=unconfined --security-opt unmask=ALL" \
  "--security-opt seccomp=unconfined --security-opt unmask=ALL --security-opt label=disable" \
  "--security-opt label=disable --security-opt unmask=/proc/*" \
  "--privileged" ; do
  echo "===== podman run --userns=auto $opts"
  podman run --rm --userns=auto $opts -v $FLATPAK_USER_DIR:/flatpak-ro:ro -v /tmp/ctr-flatpak.sh:/t.sh:ro \
    -v $HOME/user:$HOME/user localhost/proof-flatpak sh /t.sh 2>&1 | grep -vE '^$' | tail -12
done
echo "== nothing new in the root or in config/:"; ls -la ~; ls ~/config ~/config/xdg 2>/dev/null
du -sh $AM/containers/storage
EOS
  ;;
esac
