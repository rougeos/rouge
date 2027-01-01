# Trial (T103): builds Preview's package with the tools of desktop 86, installs image 37 on a
# disposable disk and runs trial/flow.py's steps named on the command line. A hosted os job with
# --setup vm --image RUN, at the repository's root.
set -euo pipefail
exec 2>&1
STEPS=${1:-first}
D86=77bfc5ef5915732673691391be4457ffd6e7fae5
src=$PWD
w=$(mktemp -d /var/tmp/t103.XXXXXX)
trap 'sudo rm -rf "$w"' EXIT
# Preview's package, x86_64.
v=$(cat .node-version)
curl -fsSL "https://nodejs.org/dist/v$v/node-v$v-linux-x64.tar.xz" | tar -C "$w" -xJf -
node=$w/node-v$v-linux-x64/bin
git fetch -q --depth 1 origin "$D86"
git worktree add -q "$w/d86" "$D86"
(
  cd "$w/d86"
  export PATH="$node:$PATH"
  rm -rf apps/preview && cp -R "$src/apps/preview" apps/preview && rm -rf apps/preview/trial apps/preview/dist
  tools/yarn install --no-immutable >"$w/yarn.log" 2>&1 || { tail -20 "$w/yarn.log"; exit 1; }
  printf '{"extension":"com.rougeos.Platform.Kit","branch":"%s-26.08","platform":"26.08","directory":"lib/kit","libraries":"lib","start":"bin/kit-run","app_branch":"stable"}\n' "${D86:0:12}" >"$w/framework.json"
  cd apps/preview
  node ../../kit/packages/cli/node/cli.mjs package --framework "$w/framework.json" --arch x86_64 --id org.example.PreviewTrial --out "$w/push/package"
)
sha256sum "$w/push/package/files/lib/app/dist/app.mjs"
cp -R apps/preview/trial/documents "$w/push/"
cp apps/preview/trial/guest.py apps/preview/trial/probe.sh "$w/push/"
# The image, sealed with throwaway keys.
RUNNER_TEMP="$w" GITHUB_ENV="$w/env" GITHUB_PATH="$w/path" os/tools/ci-prepare-vm 45 fsverity e2fsprogs >"$w/prepare.log" 2>&1
export PATH="$w/venv/bin:$PATH"
os/tools/test-keys "$w/keys" >"$w/keys.log" 2>&1
mkdir "$w/tools" "$w/guest"
zstd -dc "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C "$w/tools" -xf -
sha256sum "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst"
sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >"$w/load.log" 2>&1
sudo SEAL_OUT="$w/sealed" os/tools/seal-image "$w/tools" localhost/rouge-test:unsigned localhost/rouge-test:sealed "$w/keys" >"$w/seal.log" 2>&1
sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:sealed "$w/test.raw" 24G 1G >"$w/install.log" 2>&1
sudo env PATH="$PATH" PYTHONDONTWRITEBYTECODE=1 timeout 20m python3 -u apps/preview/trial/hosted.py "$w" "$OS_JOB_FILES" "$STEPS"
