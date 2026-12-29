# Settings

Open Settings from the launcher to manage Wi-Fi, paired Bluetooth devices,
keyboards, power, sound and your password. The app uses the current session’s services. A computer without
a battery can still have sleep settings. When a service has no reading,
Settings must not invent one or offer a write it cannot carry out.

The Password page follows the signed-in account’s allowed actions. Kit
keeps the current password, the new one and its repetition in
[native fields](../../kit/docs/proposals/password-field.md). The window
remembers which page was open and its size. Reopening the page always
starts with empty fields.

## Offline build

Use the same source revision as the Kit runtime. Prepare the locked
workspace and set `ESBUILD_BINARY_PATH` as described in
[the app delivery guide](../../os/docs/apps.md). In the repository root,
set `DESTDIR` to the image staging root and `OUT` to an empty directory
for the generated session files. Run offline.

```sh
(
  set -eu
  cd apps/settings
  cli=../../kit/packages/cli/node/cli.mjs
  node "$cli" build --entry src/main.tsx --out dist/app.mjs --css src/app.css
  installed=/usr/lib/rouge/apps/settings
  app=${DESTDIR:?}$installed
  install -d "$app/dist"
  install -m 644 package.json "$app/package.json"
  install -m 644 dist/app.mjs "$app/dist/app.mjs"
  if [ -d dist/app.locales ]; then
    install -d "$app/dist/app.locales"
    install -m 644 dist/app.locales/*.json "$app/dist/app.locales/"
  fi
  node -p 'require("./package.json").kit.id' > "$app/app-id"
  node "$cli" service-files --installed "$installed" --out "${OUT:?}"
)
```

Keep the generated paths under `OUT`. Copy `applications`, `dbus-1` and
`icons` into `/usr/share`, and `systemd/user` into `/usr/lib/systemd/user`.
The app ID is `com.rougeos.Settings`, also the name of the installed
scalable icon. The launcher reads `app-id` to prepare the app’s own
folders. Include Kit’s icon notices as for Files.

## Check the installation

In a signed-in desktop session run
`/usr/bin/kit-react start --app /usr/lib/rouge/apps/settings`, then open
Settings from the launcher. Both actions should reach the same window.
In the Wi-Fi, Bluetooth, Keyboard, Sound and Battery menus, choose the
Settings item. Each should open its own page. Repeat with the window open
and search set to “password”. Even a link to the current page should clear
the search. Closing the last window should end the app. It has no sign-in job.

Run `npm test` in this folder for the controller tests. The Kit behaviour
part `settings` opens the production bundle on Linux in a temporary home,
checks the six pages and records pictures and accessibility trees under
`build/ci-logs/settings`. A separate test entry opens the same window with
a disposable account list and a stand-in service. It checks the password
form without changing a real account.
