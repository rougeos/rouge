# A trial of T1151, not for landing. On a hosted runner (os/tools/hosted): a Fedora 44 container
# with systemd as its first process, so that the apps run under a real service manager of a person.
set -eu
image=ghcr.io/rougeos/rouge-kit-box:$(kit/tests/ci/box.sh tag)-rust
docker pull -q "$image"
docker run -d --name trial --privileged --cgroupns=private -v "$PWD:/src" "$image" \
  bash -c 'command -v /usr/lib/systemd/systemd >/dev/null || dnf install -y -q systemd >/tmp/dnf.log 2>&1; exec /usr/lib/systemd/systemd'
for _ in $(seq 90); do docker exec trial systemctl is-system-running 2>/dev/null | grep -qE 'running|degraded' && break; sleep 2; done
docker exec trial systemctl is-system-running || true
docker exec -e OLD="${OLD:-}" -w /src trial bash kit/tests/trial-t1151/root.sh
