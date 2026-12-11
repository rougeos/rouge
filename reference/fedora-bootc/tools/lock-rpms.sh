#!/usr/bin/env bash
# Regenerate os/rpms.lock.yaml from os/rpms.in.yaml, for x86_64 and aarch64,
# resolving against the rpmdb of the base image pinned in os/Containerfile.
# Runs rpm-lockfile-prototype (pinned commit) in a pinned Fedora 45 container.
# Needs network. Commit rpms.in.yaml and rpms.lock.yaml together.
set -euo pipefail
. "$(dirname "$0")/lib.sh"

base="$(base_image)"
echo "Locking against base image $base"
"$RUNTIME" run --rm -v "$ROOT/os:/os" -w /os "$FEDORA_TOOL_IMAGE" bash -euo pipefail -c "
  dnf -q install -y python3 python3-pip python3-dnf skopeo git-core >/dev/null
  pip install -q --root-user-action=ignore 'git+https://github.com/konflux-ci/rpm-lockfile-prototype@$RPM_LOCKFILE_REF'
  rpm-lockfile-prototype --image '$base' --outfile rpms.lock.yaml.new rpms.in.yaml
  mv rpms.lock.yaml.new rpms.lock.yaml
"
python3 - "$ROOT/os/rpms.lock.yaml" <<'PY' || true
import sys, re
text = open(sys.argv[1]).read()
for arch, body in re.findall(r"- arch: (\S+)\n(.*?)(?=\n- arch: |\Z)", text, re.S):
    print(f"{arch}: {body.count('  - url: ')} packages locked")
PY
