# Trial (T103): Preview's Flatpak folders, made with the tools of desktop 86 (the commit the TEST
# image's framework is built from), for both processors. Run by a hosted kit job, from kit/.
exec 2>&1
set -euxo pipefail
D86=77bfc5ef5915732673691391be4457ffd6e7fae5
cd ..
src=$PWD
git fetch -q --depth 1 origin "$D86"
git worktree add -q "$RUNNER_TEMP_DIR/d86" "$D86"
cd "$RUNNER_TEMP_DIR/d86"
rm -rf apps/preview
cp -R "$src/apps/preview" apps/preview
rm -rf apps/preview/node_modules apps/preview/dist apps/preview/trial
tools/yarn install --no-immutable | tail -30
git diff --stat
node node_modules/typescript/bin/tsc -p apps/preview && echo "types on desktop 86: ok"
printf '{"extension":"com.rougeos.Platform.Kit","branch":"%s-26.08","platform":"26.08","directory":"lib/kit","libraries":"lib","start":"bin/kit-run","app_branch":"stable"}\n' "${D86:0:12}" > "$RUNNER_TEMP_DIR/framework.json"
out=$KIT_JOB_FILES/packages
for arch in x86_64 aarch64; do
  (cd apps/preview && node ../../kit/packages/cli/node/cli.mjs package --framework "$RUNNER_TEMP_DIR/framework.json" --arch "$arch" --out "$out/real-$arch")
  (cd apps/preview && node ../../kit/packages/cli/node/cli.mjs package --framework "$RUNNER_TEMP_DIR/framework.json" --arch "$arch" --id org.example.PreviewTrial --out "$out/trial-$arch")
done
for d in "$out"/*; do echo "== ${d##*/}"; cat "$d/metadata" "$d"/export/share/applications/*.desktop; sha256sum "$d/files/lib/app/dist/app.mjs"; done
tar -C "$out" -cf "$KIT_JOB_FILES/packages.tar" .
rm -rf "$out"
