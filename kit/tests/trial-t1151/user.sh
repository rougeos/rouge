set -eu
export PATH=/opt/cargo/bin:/opt/node/bin:$PATH RUSTUP_HOME=/opt/rustup CARGO_HOME=$HOME/cargo
cd /src
git config --global --add safe.directory '*'
systemctl --version | head -1
( cd desktop/compositor && cargo build --locked --profile checked --features test-hooks --bins >/tmp/comp.log 2>&1 ) || { tail -40 /tmp/comp.log; exit 1; }
cp desktop/compositor/target/checked/rouge-compositor /tmp/compositor-new
if [ -n "$OLD" ]; then
  git fetch -q --depth 1 origin "$OLD"
  git worktree add -q /tmp/old FETCH_HEAD
  ( cd /tmp/old/desktop/compositor && CARGO_TARGET_DIR=/src/desktop/compositor/target cargo build --locked --profile checked --features test-hooks --bins >/tmp/old.log 2>&1 ) || { tail -40 /tmp/old.log; exit 1; }
  cp desktop/compositor/target/checked/rouge-compositor /tmp/compositor-old
fi
( cd desktop/system && cargo build --locked --release -p "$(sed -n 's/^name = "\(.*\)"/\1/p' helper/Cargo.toml | head -1)" >/tmp/helper.log 2>&1 ) || { tail -30 /tmp/helper.log; exit 1; }
( cd kit && crates/node-host/build-addon.sh >/tmp/addon.log 2>&1 ) || { tail -40 /tmp/addon.log; exit 1; }
npm ci --no-audit --no-fund >/tmp/npm.log 2>&1 || { tail -30 /tmp/npm.log; exit 1; }
cli=$PWD/kit/packages/cli/node/cli.mjs
for a in tools/tasks:tasks kit/apps/demo:demo; do
  d=${a%:*} n=${a#*:}
  (cd $d && node $cli build --entry src/main.tsx --out dist/app.mjs --css src/app.css >/tmp/$n.log 2>&1) || { tail -20 /tmp/$n.log; exit 1; }
  mkdir -p /usr/lib/rouge/apps/$n/dist/app.locales
  cp $d/package.json /usr/lib/rouge/apps/$n/
  cp $d/dist/app.mjs /usr/lib/rouge/apps/$n/dist/
  cp $d/dist/app.locales/*.json /usr/lib/rouge/apps/$n/dist/app.locales/
done
mkdir -p /usr/lib/rouge/dev && cp os/files/kit-play/apps.list /usr/lib/rouge/dev/
APP=kit/packages/components/test/app
cp kit/tests/trial-t1151/quitTrial.tsx $APP/
(cd $APP && node $cli build --entry quitTrial.tsx --css app.css --out dist/quitTrial.mjs >/tmp/trialapp.log 2>&1) || { tail -20 /tmp/trialapp.log; exit 1; }
cat > $HOME/task-manager.service <<U
[Service]
Slice=app.slice
ExecStart=/usr/bin/kit-react start --bundle /src/$APP/dist/quitTrial.mjs
U
mkdir -p $XDG_RUNTIME_DIR/systemd/user
cp $HOME/task-manager.service $XDG_RUNTIME_DIR/systemd/user/app-com.rougeos.TaskManager.service
systemctl --user daemon-reload
python3 -I kit/tests/trial-t1151/drive.py
