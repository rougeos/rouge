# Settings

Open Settings from the launcher to manage Wi-Fi, paired Bluetooth devices,
keyboards, appearance, wallpaper, power, sound, your password and app permissions. The app uses
the current session’s services. A computer without
a battery can still have sleep settings. When a service has no reading,
Settings must not invent one or offer a write it cannot carry out.

On the Rouge desktop, Settings waits up to three seconds for the
signed-in account before opening any page. If the account cannot be
read, the app exits before showing a window. A standalone host without
an accounts service can still open Settings.

**Appearance** has two tabs. **Theme** chooses automatic, light or dark
and the accent color, which can follow the wallpaper. **Wallpaper** shows
the one in use and offers the gradient and the pictures that come with
first-start setup, from `../onboarding/wallpapers` beside this app. Where
that folder is absent only the gradient is offered.

**Language & Time** has two tabs. **Language** sets your language, the
others you read and the region whose dates and numbers you use. **Time**
shows the date, the time and the time zone; the system cannot change
them yet, so it has no control. What cannot be read says so.

Open **Account** to see your account type. Administrators can turn on
**Developer Mode** for their own account when the system offers it.
Read the warning and enter your password in the protected field.
Turning Developer Mode off stops running environments and their
Terminal sessions. Your folders remain.

With Developer Mode on, open **Environments** to see Development and any
other environments you’ve added. Choose **Add** to name an environment,
select its base image and review the folders it can use. Projects starts
selected when available. You can add folders when the system folder
picker is available. Each environment needs at least one folder.

Open an environment to rename it, change its color or edit its folders.
Restart a running environment and reopen linked apps to apply folder
changes. Under **Apps**, only installed apps that ask to run commands
appear. An app’s commands run in the first environment you linked.
Switching it off in one environment keeps its other links. An open app
keeps access to the old folders until it quits.

The Password page follows the signed-in account’s allowed actions. Kit
keeps the current password, the new one and its repetition in
[native fields](../../kit/docs/proposals/password-field.md). The window
remembers which page was open and its size. Reopening the page always
starts with empty fields.

In **App Permissions**, the **Microphone** section lists apps you’ve
already allowed or refused. The first time an app tries to record, the
system asks you. Turning access off stops microphone input immediately.
After you turn it back on, you may need to reopen the app.

You can also choose which installed apps can ask the computer to confirm
your identity. An app learns only whether the check passed.
**Ask on Next Open** means the app still has its first permission question
to show. **Not Set** means the question has no saved answer yet. Choose
**Allow** or **Don’t Allow** there. Change a saved answer with the switch.
The change applies the next time the app starts.

**General** has **Open Apps Again When You Sign In**, on unless turned off.

If Settings can’t confirm a change, use **Check Again** to read the
current answer. This never repeats the write.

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

On an image with identity checks enabled, use a disposable account and an
app that requests this permission. Check the first question against the
answer shown in Settings. Switch it off, quit and reopen both apps, and
confirm that the answer stayed off.

With a disposable recording app and a test tone, check that no microphone
switch appears before you answer the recording question. Allow it and
check that the same recording picks up the tone. In Settings, turn the
switch off and confirm that input stops. Reopen Settings and check that
the switch is off and the app’s other permissions are unchanged. Turn it
back on and try recording again. After removing and reinstalling the app,
check that the switch stays hidden until you answer again.

Run `yarn test` ([Yarn](../../kit/README.md#yarn)) in this folder for the controller tests. The Kit behaviour
part `settings` opens the production bundle on Linux in a temporary home,
checks the five linked pages and Password, and records pictures and accessibility trees under
`build/ci-logs/settings`. A separate test entry opens the same window with
a disposable account list and a stand-in service. It checks the password
form without changing a real account. The same test entry opens App
Permissions with sample apps and holds each reply while the check reads
the microphone and identity switches. It never changes an installed app’s
permissions.
