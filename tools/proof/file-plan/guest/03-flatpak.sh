#!/usr/bin/env bash
# Guest, step 3: Flatpak with FLATPAK_USER_DIR in ~/config/cache/flatpak and a
# read-only home root. Run as root; user parts run inside the user's real
# (password) ssh session so PAM's XDG variables apply.
#   03-flatpak.sh global            write the machine-wide override (system installation)
#   03-flatpak.sh install U PW      add Flathub, install two apps sharing a runtime
#   03-flatpak.sh probe-app U PW    build a local test app whose metadata asks for home,
#                                   ~/config/secrets and ~/apps; install it
#   03-flatpak.sh sandbox U PW      what each app sees, with and without the global override
#   03-flatpak.sh routes U PW       routes to ~/apps/<id>/ without patching Flatpak
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/03-flatpak.log") 2>&1
APPS="org.gnome.Calculator org.gnome.TextEditor"
GLOBAL=/var/lib/flatpak/overrides/global
uss() { local u=$1 pw=$2; shift 2; sshpass -p "$pw" ssh -o StrictHostKeyChecking=no -o PubkeyAuthentication=no \
        -o PreferredAuthentications=password,keyboard-interactive "$u@localhost" "$@"; }

case "$1" in
global)
  echo "== $(date -u +%T) system installation before:"; ls -la /var/lib/flatpak 2>&1; flatpak --system list 2>&1 | head
  mkdir -p /var/lib/flatpak/overrides
  cat > $GLOBAL <<'EOF'
[Context]
filesystems=~/user;!home;!host;!host-etc;!host-os;
EOF
  cat $GLOBAL; flatpak --system override --show
  ;;
install)
  u=$2; pw=$3
  uss "$u" "$pw" bash -s <<'EOS'
set -x
echo "FLATPAK_USER_DIR=$FLATPAK_USER_DIR"
flatpak --version
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
t0=$(date +%s)
flatpak install --user -y --noninteractive flathub org.gnome.Calculator 2>&1 | tail -5
t1=$(date +%s)
flatpak install --user -y --noninteractive flathub org.gnome.TextEditor 2>&1 | tail -5
t2=$(date +%s)
echo "install times: calculator $((t1-t0)) s (with runtime), text editor $((t2-t1)) s"
flatpak --user list --columns=application,branch,runtime,size
for a in org.gnome.Calculator org.gnome.TextEditor; do echo "-- $a"; flatpak info --show-permissions $a; flatpak info --show-runtime $a; done
du -sh "$FLATPAK_USER_DIR" "$FLATPAK_USER_DIR"/* 2>/dev/null
ls -la ~ ; ls -la ~/config ~/config/cache
EOS
  ;;
probe-app)
  u=$2; pw=$3
  uss "$u" "$pw" bash -s <<'EOS'
set -e
B=/tmp/probebuild; rm -rf $B /tmp/proberepo; RT=$(flatpak info --show-runtime org.gnome.Calculator)
RTID=${RT%%/*}; RTV=${RT##*/}
flatpak build-init $B org.proof.Probe $RTID $RTID $RTV
mkdir -p $B/files/bin
cat > $B/files/bin/probe <<'EOF'
#!/bin/sh
echo "HOME=$HOME XDG_CONFIG_HOME=$XDG_CONFIG_HOME XDG_DATA_HOME=$XDG_DATA_HOME"
echo "ls -a \$HOME:"; ls -a "$HOME" 2>&1 | tr '\n' ' '; echo
for p in "$HOME/user" "$HOME/config" "$HOME/config/secrets" "$HOME/apps" "$HOME/apps/org.proof.Probe" "$HOME/.var/app/org.proof.Probe"; do
  if [ -e "$p" ]; then w=no; touch "$p/.w" 2>/dev/null && { w=yes; rm -f "$p/.w"; }; echo "  $p: visible, writable=$w"; else echo "  $p: absent"; fi
done
echo "home-related mounts:"; grep -E " /home| /run/host" /proc/self/mountinfo | awk '{print "  " $5, $4, $6}' | head -20
EOF
chmod +x $B/files/bin/probe
flatpak build-finish $B --command=probe --filesystem=home --filesystem=~/config/secrets --filesystem=~/apps:ro --filesystem=xdg-documents
cat $B/metadata
flatpak build-export /tmp/proberepo $B
flatpak remote-add --user --no-gpg-verify --if-not-exists proberepo /tmp/proberepo
flatpak install --user -y --noninteractive proberepo org.proof.Probe
mkdir -p ~/config/secrets ~/user/documents
EOS
  ;;
sandbox)
  u=$2; pw=$3; H=/home/$u
  # With the read-only root no app starts at all ("mkdirat(.var): Read-only file
  # system"), so the permission questions are answered with the root made writable
  # for this part only; ~/.var is removed afterwards.
  mount -o remount,bind,rw $H
  echo "===== read-only root lifted for the permission tests"
  for mode in with-global without-global; do
    if [ $mode = without-global ]; then mv $GLOBAL $GLOBAL.off; else [ -f $GLOBAL.off ] && mv $GLOBAL.off $GLOBAL; fi
    echo "===== $mode"
    uss "$u" "$pw" 'flatpak run org.proof.Probe; echo "--- Calculator sandbox:"; flatpak run --command=sh org.gnome.Calculator -c "ls -a \$HOME; grep -E \" /home\" /proc/self/mountinfo | awk \"{print \\\$5, \\\$6}\""'
  done
  [ -f $GLOBAL.off ] && mv $GLOBAL.off $GLOBAL
  echo "===== per-app negation written by a store (user installation override)"
  uss "$u" "$pw" 'flatpak override --user --nofilesystem="~/config/secrets" --nofilesystem="~/apps" org.proof.Probe; cat $FLATPAK_USER_DIR/overrides/org.proof.Probe; flatpak run org.proof.Probe'
  echo "===== where grants go"
  uss "$u" "$pw" 'flatpak permission-set background background org.proof.Probe yes 2>&1; flatpak permissions 2>&1 | head; ls -la $XDG_DATA_HOME/flatpak/db 2>&1; ls $FLATPAK_USER_DIR/overrides; ls -la ~'
  echo "== what the runs left in the root:"; ls -la $H; find $H/.var -maxdepth 3 2>/dev/null
  rm -rf $H/.var; mount -o remount,bind,ro $H
  ;;
routes)
  u=$2; pw=$3; H=/home/$u
  [ "${4:-}" = "B" ] && skipA=1
  if [ -z "${skipA:-}" ]; then
  echo "===== where app data goes by default (read-only root)"
  uss "$u" "$pw" 'flatpak run --command=sh org.gnome.Calculator -c "echo HOME=\$HOME XDG_CONFIG_HOME=\$XDG_CONFIG_HOME; mkdir -p \$XDG_CONFIG_HOME/t && echo wrote-config"; echo "exit=$?"; ls -la ~'
  echo "===== route A: per-app HOME (HOME=~/apps/<id>) for flatpak run"
  uss "$u" "$pw" 'id=org.proof.Probe; mkdir -p ~/apps/$id; HOME=$HOME/apps/$id flatpak run $id; echo "exit=$?"; find ~/apps/$id -maxdepth 4 | head'
  fi
  echo "===== route B: root helper gives the app its own mount namespace with ~/.var/app/<id> -> ~/apps/<id>/data"
  id=org.proof.Probe; uid=$(id -u $u)
  mkdir -p $H/apps/$id/data; chown $u:$u $H/apps/$id $H/apps/$id/data
  cat > /tmp/routeb.sh <<EOF
set -e
mkdir -p /run/rouge-realhome; mount --rbind $H /run/rouge-realhome   # rbind: the root is ro, the three subvolumes are rw submounts
mount -t tmpfs -o mode=755,uid=0,gid=0 tmpfs $H
for d in apps config user; do mkdir $H/\$d; mount --bind /run/rouge-realhome/\$d $H/\$d; done
mkdir -p $H/.var/app/$id; mount --bind /run/rouge-realhome/apps/$id/data $H/.var/app/$id
umount -l /run/rouge-realhome
mount -o remount,ro,bind $H
exec setpriv --reuid=$uid --regid=$uid --init-groups env HOME=$H XDG_RUNTIME_DIR=/run/user/$uid \
  DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$uid/bus FLATPAK_USER_DIR=$H/config/cache/flatpak \
  XDG_CONFIG_HOME=$H/config/xdg/config XDG_DATA_HOME=$H/config/xdg/data XDG_CACHE_HOME=$H/config/cache XDG_STATE_HOME=$H/config/xdg/state \
  flatpak run --command=sh $id -c 'probe; echo data > \$XDG_CONFIG_HOME/route-b-proof && echo wrote \$XDG_CONFIG_HOME/route-b-proof'
EOF
  # keep a session alive so /run/user/<uid> exists
  uss "$u" "$pw" 'sleep 30' & sleep 5
  unshare -m --propagation slave bash /tmp/routeb.sh   # slave: the document portal mounts its FUSE fs later, in the host namespace; echo "exit=$?"
  echo "on the real disk:"; find $H/apps/$id -maxdepth 4; ls -la $H
  wait
  ;;
esac
