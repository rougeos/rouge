#!/bin/bash
# TRIAL (task T2068), on a throw-away branch only: the TEST app with Software's
# catalog reader as its helper, installed from the repository a base run built,
# on the stock Freedesktop Platform from Flathub, and the reader run inside its
# sandbox as kit/docs/app-helper.md says to start it.
#
#   reader-trial.sh APP_REPO.tar.zst READER_ARTIFACT_FOLDER
set -euo pipefail
tarball=$(readlink -f "$1") reader=$(readlink -f "$2")
"$GITHUB_WORKSPACE/os/tools/ci-apt-install" -y flatpak dbus
sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0 || true
d=$(mktemp -d)
tar --zstd -xf "$tarball" -C "$d"
export HOME=$d/home XDG_RUNTIME_DIR=$d/run
mkdir -p "$HOME" "$XDG_RUNTIME_DIR"; chmod 700 "$XDG_RUNTIME_DIR"
arch=$(flatpak --default-arch)
flatpak --version
flatpak build-update-repo "$d/repo" > /dev/null
flatpak --user remote-add flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak --user remote-add --no-gpg-verify trial "file://$d/repo"
flatpak --user install -y --noninteractive --no-related flathub "org.freedesktop.Platform/$arch/26.08"
kit=$(sed -n 's/^\(runtime\/com\.rougeos\.Platform\.Kit\/[^ ]*\) .*/\1/p' "$d/refs.txt")
flatpak --user install -y --noninteractive trial "$kit" com.rougeos.TestSample
flatpak --user info com.rougeos.TestSample
flatpak --user info --show-commit "org.freedesktop.Platform/$arch/26.08"

cat > "$d/inside.mjs" <<'JS'
import { spawnSync, execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { openSync, closeSync, writeFileSync, readFileSync, readdirSync, statSync } from "node:fs";
import { gzipSync } from "node:zlib";
import assert from "node:assert/strict";

const path = "/app/lib/app/bin/catalog-reader";
const bundle = '<bundle type="flatpak">app/org.example.Maps/x86_64/stable</bundle>';
const component = `<component type="desktop-application"><name>Maps &amp; Hikes</name><summary>Plan a trip</summary>${bundle}</component>`;
const run = (bytes) => {
  writeFileSync("/tmp/catalog.xml.gz", bytes);
  const fd = openSync("/tmp/catalog.xml.gz", "r");
  const r = spawnSync(path, [String(process.pid)], { cwd: "/", env: {}, stdio: ["ignore", "pipe", "ignore", fd], timeout: 10_000, killSignal: "SIGKILL" });
  closeSync(fd);
  return { status: r.status, signal: r.signal, out: String(r.stdout) };
};
console.log("glibc of the Platform:", String(execFileSync("ldd", ["--version"])).split("\n")[0]);
console.log("mode and size:", (statSync(path).mode & 0o7777).toString(8), statSync(path).size);
console.log("sha256:", createHash("sha256").update(readFileSync(path)).digest("hex"));
console.log(String(execFileSync("ldd", [path])));
console.log("licenses:", readdirSync("/app/share/licenses/com.rougeos.TestSample/catalog-reader/crates").join(" "));
const good = run(gzipSync(`<components>${component}</components>`));
console.log("a catalog:", JSON.stringify(good));
assert.deepEqual(good, { status: 0, signal: null, out: '{"bundle":"app/org.example.Maps/x86_64/stable","name":"Maps & Hikes","summary":"Plan a trip"}\n{"components":1,"records":1}\n' });
const cut = run(gzipSync(`<components>${component}</components>`).subarray(0, -1));
console.log("a cut catalog:", JSON.stringify(cut));
assert.equal(cut.status, 1);
console.log("TRIAL PASSED");
JS
dbus-run-session -- flatpak run --user --command=/app/lib/kit/bin/node com.rougeos.TestSample --input-type=module -e "$(cat "$d/inside.mjs")"
echo "the element's own file: $(stat -c %s "$reader/catalog-reader") bytes, sha256 $(sha256sum < "$reader/catalog-reader")"
find "$reader/licenses" -type f | sed "s#^$reader/##" | sort
cat "$reader/licenses/crates/INDEX"
