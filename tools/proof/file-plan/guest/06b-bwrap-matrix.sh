#!/usr/bin/env bash
# Guest, step 6b: which Podman options let bubblewrap (and Flatpak) run inside a rootless
# container? Run as the user, inside their session.
F=$FLATPAK_USER_DIR
for userns in keep-id auto; do
for opts in "" "--cap-add=SYS_ADMIN" "--security-opt seccomp=unconfined" \
            "--security-opt seccomp=unconfined --security-opt systempaths=unconfined" \
            "--cap-add=SYS_ADMIN --security-opt seccomp=unconfined --security-opt systempaths=unconfined" \
            "--privileged"; do
  r=$(podman run --rm --userns=$userns $opts -v $F:/flatpak-ro:ro localhost/proof-flatpak sh -c '
    unshare -U true 2>/dev/null && u=ok || u=fail
    bwrap --ro-bind / / --dev /dev --proc /proc --unshare-pid true 2>/dev/null && b=ok || b=fail
    bwrap --ro-bind / / --dev /dev --unshare-user --unshare-pid true 2>/dev/null && bn=ok || bn=fail
    export FLATPAK_USER_DIR=/flatpak-ro HOME=/tmp/h XDG_DATA_HOME=/tmp/h/d; mkdir -p /tmp/h
    flatpak run --command=true org.gnome.Calculator//stable >/tmp/o 2>&1 && f=ok || f="fail: $(grep -v CRITICAL /tmp/o | grep -v gfileinfo | tail -1)"
    echo "unshare-U=$u bwrap+proc=$b bwrap-noproc=$bn flatpak=$f"' 2>&1 | tail -1)
  echo "--userns=$userns $opts => $r"
done; done
