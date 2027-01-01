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
It never saves a selection or resource history.

Select the app to act on the group, or expand it and select one copy.
Quit asks the app to close its windows, so it can offer to save changes.
Force Quit asks for confirmation first. It stops the selected copies and
their helpers, which can lose unsaved changes. When the desktop cannot
match a helper to one copy, only the group is available.

Some apps, including Files, stay ready in the background after their
windows close. Task Manager keeps showing their resource use. If you
choose Quit again with no windows open, it tells you there are no
windows to close.

If a copy stays open, Task Manager follows the desktop’s latest reply for
that copy. It points to Force Quit while a copy is unresponsive. A reply
from another copy cannot clear the warning. If the desktop cannot tell
whether the app is responding, Task Manager says only that it is still open.

The selection tracks the original launches. A sandbox may outlive the
unit that started it, so both actions use the live units of those launches.
A new copy opened while the warning is visible must survive.
While an app starts, a selection takes in what is then learned of the same
launch: its first details, and units such as a sandbox's. It never does so
while the warning is open.

## Checks

From the repository root, run `tools/yarn workspace @rouge-apps/task-manager run test`
and `tools/yarn workspace @rouge-apps/task-manager run build`. The tests use generated
readings and scratch databases.

On an installed image, open Task Manager from the launcher. Compare a
built-in app and an installed app with the session’s resource readings.
Open two copies of the same app, expand their group, then close one and
check the selection. Repeat with a second account signed in. Each window
should list its own account’s apps only. Close and reopen Task Manager to
check its search, sort order and size.

Use disposable documents to test Quit. Cancel a save prompt and check
that the document stays open, then quit that copy and check that the
other stays open. Cancel a Force Quit warning, then repeat and confirm.
Check that the selected copy's helpers exit with it. Repeat on the group
and open a replacement while the warning is visible. Check that the new
copy and the other account's apps keep running.

Quit a group with one unresponsive copy. Check that the warning goes
away when that copy responds or exits and that Force Quit still needs
its own press and confirmation.

Open two Files windows. Select Files in Task Manager and choose Quit.
Check that both windows close, Files stays listed and the message
explains why. Choose Quit again and check the message for no windows.
