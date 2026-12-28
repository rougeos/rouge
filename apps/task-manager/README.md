# Task Manager

Task Manager shows the signed-in account’s running apps. The desktop starts
it as `com.rougeos.TaskManager` from the image. A sandbox cannot read these
figures. The process exits when its window closes.

Use the chevron to see individual launches. The table uses Kit’s
`apps.running` for totals, `apps.names` for installed labels and icons, and
`apps.copies` for launch details. A launch may own more than one system unit.
If Kit cannot tell which units belong together, the app shows the total
without a count. A dash means the reading is unavailable. CPU usage of
100% represents one core. A group and its launches can refresh at different
times.

The window saves the search text, sort order and size in its own database.
It never saves a selection or resource history. Quit and Force Quit are
disabled in the live table until the desktop can check the selected
launches again. Only the canvas lets you try them with sample data.

## Checks

From the repository root, run `npm test -w @rouge-apps/task-manager`
and `npm run build -w @rouge-apps/task-manager`. The tests use generated
readings and scratch databases.

On an installed image, open Task Manager from the launcher. Compare a
built-in app and an installed app with the session’s resource readings.
Open two copies of the same app, expand their group, then close one and
check the selection. Repeat with a second account signed in. Each window
should list its own account’s apps only. Close and reopen Task Manager to
check its search, sort order and size.
