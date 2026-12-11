#!/usr/bin/env bash
# Guest, step 2: XDG relocation with a read-only home root.
#   02-xdg.sh env            install the session environment (pam_env + environment.d)
#   02-xdg.sh run USER PW    sign in over ssh with the password (a real PAM session),
#                            run ordinary programs under strace, list every attempt
#                            to write directly in the home root
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/02-xdg.log") 2>&1
case "$1" in
env)
  # Fedora test bed only: homed's LUKS homes carry no SELinux labels, so sshd
  # cannot enter them when enforcing. Our OS has no SELinux (D18).
  setenforce 0
  dnf -y -q install sshpass git gnupg2 vim-enhanced wget2-wget sqlite nano tmux htop less python3 openssh-clients >/dev/null 2>&1
  # pam_env (login sessions) ...
  sed -i '/# rouge-proof/,$d' /etc/security/pam_env.conf
  cat >> /etc/security/pam_env.conf <<'EOF'
# rouge-proof
XDG_CONFIG_HOME DEFAULT=/home/@{PAM_USER}/config/xdg/config
XDG_DATA_HOME   DEFAULT=/home/@{PAM_USER}/config/xdg/data
XDG_STATE_HOME  DEFAULT=/home/@{PAM_USER}/config/xdg/state
XDG_CACHE_HOME  DEFAULT=/home/@{PAM_USER}/config/cache
FLATPAK_USER_DIR DEFAULT=/home/@{PAM_USER}/config/cache/flatpak
EOF
  # ... and the systemd user manager. Not /etc/environment.d: on this test bed a
  # file there with ${HOME} reached PAM login sessions *unexpanded*
  # ("${HOME}/config/..." literally) and overrode pam_env. A user environment
  # generator expands $HOME itself and does not leak.
  rm -f /etc/environment.d/50-rouge-xdg.conf
  install -D -m 755 /opt/proof/50-rouge-xdg /etc/systemd/user-environment-generators/50-rouge-xdg
  grep -n pam_env /etc/pam.d/{sshd,system-auth,password-auth,systemd-user,login} 2>/dev/null
  ;;
run)
  u=$2; pw=$3
  cat > /tmp/xdg-user.sh <<'EOS'
set -u
H=$HOME
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_STATE_HOME" "$XDG_CACHE_HOME"
echo "session env:"; env | grep -E '^(HOME|XDG_|FLATPAK)' | sort
echo "user manager env:"; systemctl --user show-environment 2>&1 | grep -E '^(XDG_CONFIG|XDG_DATA_HOME|XDG_STATE|XDG_CACHE|FLATPAK)'
T=$(mktemp -d /tmp/xdgtrace.XXXX)
tr() { name=$1; shift; strace -f -qq -o "$T/$name" -e trace=openat,open,creat,mkdir,mkdirat,rename,renameat2,unlink,unlinkat,symlink,symlinkat,link,linkat "$@" >/dev/null 2>"$T/$name.err" </dev/null; echo "$name exit=$?"; }
tr bash-history bash -ic 'echo hi; history -a; exit'
tr less sh -c 'echo x | less -F'
tr python-repl sh -c 'printf "1+1\n" | python3 -i -q'
tr git sh -c 'cd /tmp && rm -rf gt && git init -q gt && cd gt && git config --global user.name P && git commit -q --allow-empty -m x'
tr ssh-keygen ssh-keygen -q -t ed25519 -N "" -f /tmp/k$$
tr ssh-knownhosts ssh -o StrictHostKeyChecking=accept-new -o BatchMode=yes -p 22 localhost true
tr gpg sh -c 'gpg --batch --list-keys'
tr vim vim -es -c 'set viminfo+=n' -c 'wq! /tmp/vimx'
tr wget wget -q -O /dev/null https://example.com
tr sqlite3 sh -c 'echo "select 1;" | sqlite3 -interactive :memory:'
tr nano sh -c 'TERM=xterm timeout 2 nano /tmp/nanox'
tr tmux sh -c 'tmux new -d -s t sleep 1; sleep 0.5; tmux kill-server'
tr podman podman info --format '{{.Store.GraphRoot}}'
tr flatpak flatpak --user remotes
tr pip python3 -m pip --version
echo
echo "== writes aimed at the home root (path directly under $H that is not apps/config/user):"
grep -hE "\"$H/[^/\"]+\"?" "$T"/* 2>/dev/null | grep -vE "\"$H/(apps|config|user)(/|\")" \
  | grep -E 'O_CREAT|O_WRONLY|O_RDWR|mkdir|rename|unlink|link|creat\(' | sed -E 's/^[0-9]+ +//' | sort | uniq -c | sort -rn | head -60
echo "== by program:"
for f in "$T"/*; do case $f in *.err) continue;; esac
  n=$(grep -E "\"$H/[^/\"]+" "$f" | grep -vE "\"$H/(apps|config|user)(/|\")" | grep -cE 'O_CREAT|O_WRONLY|O_RDWR|mkdir|rename|creat\(')
  e=$(grep -E "\"$H/[^/\"]+" "$f" | grep -vE "\"$H/(apps|config|user)(/|\")" | grep -oE 'E(ACCES|ROFS|PERM)' | sort -u | tr '\n' ' ')
  echo "$(basename "$f"): root-write attempts=$n errors=[$e] stderr: $(head -c 200 "$f.err" | tr '\n' ' ')"
done
echo "== home root afterwards:"; ls -la "$H"
echo "== what landed in config/:"; find "$H/config" -maxdepth 4 | head -50
EOS
  chmod 644 /tmp/xdg-user.sh
  t0=$(date +%s%N)
  sshpass -p "$pw" ssh -o StrictHostKeyChecking=no -o PubkeyAuthentication=no -o PreferredAuthentications=password,keyboard-interactive "$u@localhost" true
  echo "ssh password sign-in incl. home activation: $(( ($(date +%s%N)-t0)/1000000 )) ms"
  sshpass -p "$pw" ssh -o StrictHostKeyChecking=no -o PubkeyAuthentication=no -o PreferredAuthentications=password,keyboard-interactive "$u@localhost" 'bash /tmp/xdg-user.sh'
  ;;
esac
