# Checking the apps

Run these commands from the repository root on a [Linux test machine](../kit/README.md#set-up)
with Node 26. Run `tools/yarn install` once, then `tools/yarn run typecheck` to check Kit and each app’s `src`.

| App | Run its tests | Examples |
| --- | --- | --- |
| Files | `tools/yarn workspace @rouge-apps/files run test` | Folder changes, selection, saved windows and transfers |
| Preview | `tools/yarn workspace @rouge-apps/preview run test` | Document identity, page changes and cancelled reads |
| Settings | `tools/yarn workspace @rouge-apps/settings run test` | Default apps, updates, storage and brightness |
| Software | `tools/yarn workspace @rouge-apps/app-store run test` | Catalog search, refresh and installation progress |
| Task Manager | `tools/yarn workspace @rouge-apps/task-manager run test` | App names and resource readings across restarts |

Each command runs only the app’s `test/*.test.mjs`. Files and Preview can skip cases
without Kit’s native module. Kit’s Linux unit job runs the type check and `tools/yarn test`,
which checks the lock file and runs all workspace test scripts.

For Files and Settings window tests, [build Kit’s native module and vinput](../kit/README.md#build)
from `kit/`. Set `KIT_ADDON_FEATURES=test-hooks` when building the module.

## Files windows and the installed image

`(cd kit && bash packages/components/test/behaviour.sh --only files-home)`
runs Kit’s Linux checks for browsing a generated account, reopening in the same
process and restoring after restart. For restore, point `KIT_COMPOSITOR` at the
[compositor built with test hooks](../desktop/compositor/README.md#build).
An `UNJUDGED` restore leaves that case untested.

On the [installed test image](../os/docs/install.md), follow the
[Files launch instructions](files/README.md#runtime) as the signed-in user.
The OS `play` job records [G8](../os/docs/apps.md#the-checks) for Files at sign-in,
on activation and when the desktop opens a folder.

## Settings providers

- `node --test apps/settings/test/provider/*.test.mjs` checks search and replies from a test provider.
- `(cd kit && bash ../apps/settings/test/provider/check.sh)` also checks switch state, focus and accessibility in a headless session.
- `bash apps/settings/test/flatpak/run.sh` checks install, update, rollback and removal of a signed test app offline. The [trial](settings/test/flatpak/trial.py) uses a shell provider. Use a disposable unprivileged account with bubblewrap, Flatpak, GnuPG, Bash, ldd and Python 3.
- With those tools and `/usr/bin/node`, add `--deployment` to `check.sh` to check search results and controls in a test window through those changes.

## Software catalog reader

Skip this step if `apps/app-store/catalog-reader/README.md` is absent. With Rust
and the locked crates cached, test the native reader on generated gzip files.
The tests cover errors and cancellation and leave Software’s index untouched.

```sh
(cd apps/app-store/catalog-reader && cargo build --release --locked --offline && node --test test/reader.test.mjs)
```
