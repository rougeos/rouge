---
id: T2546
title: Apps — how long an app's temporary files stay, and in one place or two
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:29Z
priority: high
---

## Goal

The owner, 2026-12-28, through the lead coordinator:

"where is the per-app tmp dir. I thought it would be in user/applications/<id>/tmp. But apparently it's elsewhere? Also, it gets deleted on every app close. Would that be too aggressive compared to other OSes? Get me a task in my inbox to discuss this."

An app from a store has two places today. `~/apps/<id>/tmp` is on disk and is what `TMPDIR` names (D513, T756): emptied at sign-in, and files untouched for 30 days go.

`/tmp` in its sandbox is private and in memory, Flatpak's own way: empty again at the app's next start. Which one an app uses is up to the app.

## Choice

How long should an app's temporary files stay?

**No, nobody else deletes them at sign-in.** The others delete at a restart, after some days without use, or both. Ours is stricter in one case: when you sign out and in again without a restart.

**What the others do**

- **Mac, most apps:** the files are on disk and stay when the app closes. They go at a restart, and once nothing has touched them for 3 days. The 3 days are in the cleaning job of a Mac we looked at; it had been on for 37 days and held nothing older than its last restart.
- **Mac, apps from the App Store:** each has a temporary folder of its own. In 2024 an Apple engineer wrote that macOS does not seem to empty it, neither at a restart nor after some days, and that the app should do it.
- **Fedora, Arch and Debian 13:** `/tmp` is in memory, so it is empty after a restart. The usual rule also deletes there what nobody used for 10 days. A second place on disk, `/var/tmp`, survives a restart, and files go after 30 days without use.
- **Ubuntu (as of 2024):** `/tmp` is on disk. We found no reliable word on what its newest version does.
- **Flatpak apps on any of these:** `/tmp` is the app's own, in memory, and gone when the app closes. Their folder on disk stays, and we found no rule that empties it.
- **Windows:** the files stay on disk. By default Windows cleans up when the disk gets full.

**What ours does today:** an app that asks the system for a temporary folder gets `apps/<app>/tmp`, on disk. It stays when the app closes, and is emptied at each sign-in or after 30 days without use. An app that writes to `/tmp` instead gets Flatpak's place in memory, gone when the app closes.

**Why sign-in:** your folder is encrypted. After a restart nothing in it can be deleted before you sign in. We then made it every sign-in, which is more than that reason needs.

**What you decide:**

a) One folder on disk for both ways, emptied at the first sign-in after a restart, or after 30 days without use. Signing out and in again deletes nothing. This is what a Mac does, with 30 days instead of 3. The other side: on a computer that is never restarted, forgotten files take room for up to 30 days.

b) The same, but emptied at every sign-in. Less stays behind. The other side: sign out for a moment, and what an app had kept there is gone.

c) As it is: two places. Nothing to build. The other side: `/tmp` is small (about 3 GB on a computer with 32 GB of memory, shared by all open apps), and what is in it is gone after a crash.

**An example:** a photo app writes 5 GB of undo steps to `/tmp` and crashes. You sign out and in, and open it again. With a) the files are still there; whether the app uses them is up to the app. With b) they are gone. With c) they never fitted, and the app's work failed.

I lean to a) now; before I leaned to b). For a) and b) we change Flatpak, the part that starts apps from a store. Neither is built or tried yet, and we have not counted how many apps use `/tmp`.

1. One folder on disk: emptied after a restart, or after 30 days unused
2. One folder on disk: emptied at every sign-in, or after 30 days unused
3. As it is: two places

Lean: 1

## Answer

- 2026-12-29T06:39Z option 1: One folder on disk: emptied after a restart, or after 30 days unused; I think if macOS does 3 days, we can get away with shorter than 30 days. Maybe 10 days?

## Done when

- [x] The owner has chosen where an app's temporary files are and how long they stay
- [x] The choice is a decision record that refines D513, and specs/03-app-model.md sections 4.4 and 4.6 and os/docs/apps.md say the same
- [x] If something changes, an image test shows it for an app from a store: both places, after a close, after a crash and after a sign-in

## Log

- 2026-12-29T05:12Z asked: How long should the temporary files of an app stay, and in one place or two? Apps write temporary files while they work: a half-finished export, part of a download, the undo steps of a large picture. You asked on 28 December where they are, and whether deleting them at every close is too strict. **How it is today, for an app from a store:** there are two places, and the app picks one without telling you. - **The app's own folder, on disk:** `apps/<app>/tmp` in your account's folder, the place you remembered. An app that asks the system for a temporary folder gets this one. It is not emptied when the app closes. It is emptied when you sign in, before any app starts, and a file that nothing touched for 30 days is deleted. - **`/tmp`, in the computer's memory (RAM):** some apps do not ask and write to the old, fixed place `/tmp`. Each app gets a private one, and it is empty again the next time the app starts. This is most likely what you saw; we have not checked it with that app. It is also small: about 3 GB on a computer with 32 GB of memory, shared by all your open apps. **Other systems:** on a Mac and on most Linux systems, temporary files stay after an app closes or crashes. They go at a restart, or after some days without use. Windows leaves most of them until somebody cleans up. **The same with every choice:** no app from a store sees another app's temporary files, and they are in no backup and not in the file history. **What you decide** is what happens with the second place: a) One folder for both, on disk, with the rule that the first already has. Whatever way an app takes, its files are in `apps/<app>/tmp`, stay when it closes or crashes, and go at your next sign-in or after 30 days. The other side: files that an app forgets take room on your disk until then, and private ones, such as a picture you had open, stay there as long. b) One folder for both, on disk, emptied each time the app starts. Nothing forgotten stays for long, and there is room for large files. The other side: after a crash the app finds nothing to go on from. This would be stricter than today for the apps that ask the system. c) As it is. Nothing to build. The other side: an app that uses `/tmp` can run out of room with a large picture or video, and after a crash its files there are gone. **An example:** a photo app writes 5 GB of undo steps to `/tmp` and crashes. The disk has 100 GB free. With a) they fit, and are still there when you open the app again; whether it uses them is up to the app. With b) they fit, and are gone when you open it again. With c) they do not fit on a computer with 32 GB of memory, and the app's work fails. I lean to a): it is closest to what a Mac and most Linux systems do, and it is one rule instead of two. For a) and b) we change Flatpak, the part of the system that starts apps from a store. Neither has been built or tried yet, and we have not counted how many apps use `/tmp`. (1: One folder on disk: emptied at sign-in, or after 30 days unused; 2: One folder on disk: emptied each time the app starts; 3: As it is: two places)
- 2026-12-29T05:13Z reworded: How long should the temporary files of an app stay, and in one place or two? Apps write temporary files while they work: a half-finished export, part of a download, the undo steps of a large picture. You asked on 28 December where they are, and whether deleting them at every close is too strict. **How it is today, for an app from a store:** there are two places, and the app picks one without telling you. - **The app's own folder, on disk:** `apps/<app>/tmp` in your account's folder, the place you remembered. An app that asks the system for a temporary folder gets this one. It is not emptied when the app closes. It is emptied when you sign in, before any app starts, and a file that nothing touched for 30 days is deleted. - **`/tmp`, in the computer's memory (RAM):** some apps do not ask and write to the old, fixed place `/tmp`. Each app gets a private one, and it is empty again the next time the app starts. This is most likely what you saw, but we have not checked it. It is also small: about 3 GB on a computer with 32 GB of memory, shared by all your open apps. **Other systems:** on a Mac and on most Linux systems, temporary files stay after an app closes or crashes. They go at a restart, or after some days without use. Windows leaves most of them until somebody cleans up. **The same with every choice:** no app from a store sees another app's temporary files, and they are in no backup and not in the file history. **What you decide** is what happens with the second place: a) One folder for both, on disk, with the rule that the first already has. Whatever way an app takes, its files are in `apps/<app>/tmp`, stay when it closes or crashes, and go at your next sign-in or after 30 days. The other side: files that an app forgets take room on your disk until then, and private ones, such as a picture you had open, stay there as long. b) One folder for both, on disk, emptied each time the app starts. Nothing forgotten stays for long, and there is room for large files. The other side: after a crash the app finds nothing to go on from. This would be stricter than today for the apps that ask the system. c) As it is. Nothing to build. The other side: an app that uses `/tmp` can run out of room with a large picture or video, and after a crash its files there are gone. **An example:** a photo app writes 5 GB of undo steps to `/tmp` and crashes. The disk has 100 GB free. With a) they fit, and are still there when you open the app again; whether it uses them is up to the app. With b) they fit, and are gone when you open it again. With c) they do not fit on a computer with 32 GB of memory, and the app's work fails. I lean to a): it is closest to what a Mac and most Linux systems do, and it is one rule instead of two. For a) and b) we change Flatpak, the part of the system that starts apps from a store. Neither has been built or tried yet, and we have not counted how many apps use `/tmp`. (1: One folder on disk: emptied at sign-in, or after 30 days unused; 2: One folder on disk: emptied each time the app starts; 3: As it is: two places)
- 2026-12-29T05:42Z priority: high
- 2026-12-29T06:36Z answered: You haven't actually explained what mac/other distros do. Do they delete on signin too?
- 2026-12-29T06:38Z asked: How long should an app's temporary files stay? **No, nobody else deletes them at sign-in.** The others delete at a restart, after some days without use, or both. Ours is stricter in one case: when you sign out and in again without a restart. **What the others do** - **Mac, most apps:** the files are on disk and stay when the app closes. They go at a restart, and once nothing has touched them for 3 days. The 3 days are in the cleaning job of a Mac we looked at; it had been on for 37 days and held nothing older than its last restart. - **Mac, apps from the App Store:** each has a temporary folder of its own. In 2024 an Apple engineer wrote that macOS does not seem to empty it, neither at a restart nor after some days, and that the app should do it. - **Fedora, Arch and Debian 13:** `/tmp` is in memory, so it is empty after a restart. The usual rule also deletes there what nobody used for 10 days. A second place on disk, `/var/tmp`, survives a restart, and files go after 30 days without use. - **Ubuntu (as of 2024):** `/tmp` is on disk. We found no reliable word on what its newest version does. - **Flatpak apps on any of these:** `/tmp` is the app's own, in memory, and gone when the app closes. Their folder on disk stays, and we found no rule that empties it. - **Windows:** the files stay on disk. By default Windows cleans up when the disk gets full. **What ours does today:** an app that asks the system for a temporary folder gets `apps/<app>/tmp`, on disk. It stays when the app closes, and is emptied at each sign-in or after 30 days without use. An app that writes to `/tmp` instead gets Flatpak's place in memory, gone when the app closes. **Why sign-in:** your folder is encrypted. After a restart nothing in it can be deleted before you sign in. We then made it every sign-in, which is more than that reason needs. **What you decide:** a) One folder on disk for both ways, emptied at the first sign-in after a restart, or after 30 days without use. Signing out and in again deletes nothing. This is what a Mac does, with 30 days instead of 3. The other side: on a computer that is never restarted, forgotten files take room for up to 30 days. b) The same, but emptied at every sign-in. Less stays behind. The other side: sign out for a moment, and what an app had kept there is gone. c) As it is: two places. Nothing to build. The other side: `/tmp` is small (about 3 GB on a computer with 32 GB of memory, shared by all open apps), and what is in it is gone after a crash. **An example:** a photo app writes 5 GB of undo steps to `/tmp` and crashes. You sign out and in, and open it again. With a) the files are still there; whether the app uses them is up to the app. With b) they are gone. With c) they never fitted, and the app's work failed. I lean to a) now; before I leaned to b). For a) and b) we change Flatpak, the part that starts apps from a store. Neither is built or tried yet, and we have not counted how many apps use `/tmp`. (1: One folder on disk: emptied after a restart, or after 30 days unused; 2: One folder on disk: emptied at every sign-in, or after 30 days unused; 3: As it is: two places)
- 2026-12-29T06:39Z answered: option 1 (One folder on disk: emptied after a restart, or after 30 days unused); I think if macOS does 3 days, we can get away with shorter than 30 days. Maybe 10 days?
- 2026-12-29T06:46Z The decision is written: D474. Closing an app, a crash, or signing out and in again deletes nothing.
  - A work branch builds it now. For apps from a store that is a change to Flatpak, so it is tried on a machine first.
- 2026-12-29T06:46Z checked: The owner has chosen where an app's temporary files are and how long they stay
- 2026-12-29T06:47Z started
- 2026-12-29T07:18Z Built on base/app-tmp (not pushed): a Flatpak app's /tmp is its tmp folder (Flatpak patch 0018); emptied once after a restart by a user unit marked with the boot id; 10 days. Tried on a build machine with the patched Flatpak: sockets, locks, exec, two copies, sub-sandbox, --sandbox, and LibreOffice killed and started again.
- 2026-12-29T07:47Z Committed on base/app-tmp, not pushed. The now-playing picture reader reads an app's /tmp from the same folder now; its check passes. Image tests are written and not yet run: they need an image run.
- 2026-12-29T07:48Z Built on a branch and read: /tmp and the app's own temporary folder are one, emptied at the first sign-in after a restart.
  - Next: the daily cleaning leaves a running app's folder alone. For image 26.
- 2026-12-29T07:53Z The daily cleaning leaves a running app's temporary folder alone (committed, not pushed). Next: merge with the permission branch, one Flatpak build, trials.
- 2026-12-29T08:16Z Merged with the permission branch; Flatpak built with both patches. Cleaning trial: a running app keeps its socket and files, a closed one loses them; /tmp and permission trials pass in a container. Not run on an image.
- 2026-12-29T08:16Z The daily cleaning leaves the folder of a running app alone. Built and read, for image 26; its new image tests have not run yet.
- 2026-12-29T14:46Z Seen on image 27: a cover picture that an app names in its /tmp is not shown by the menu bar until the desktop's next version, which looks for it at the new place. The other folders work.
- 2026-12-29T18:24Z checked: The choice is a decision record that refines D513, and specs/03-app-model.md sections 4.4 and 4.6 and os/docs/apps.md say the same
- 2026-12-29T18:24Z checked: If something changes, an image test shows it for an app from a store: both places, after a close, after a crash and after a sign-in
- 2026-12-29T18:29Z On main and shown on an image: both places, after a close, a crash, a sign-out and a restart (test F12). The record says that it is built.
- 2026-12-29T18:29Z done
