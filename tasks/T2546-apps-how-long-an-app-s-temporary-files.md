---
id: T2546
title: Apps — how long an app's temporary files stay, and in one place or two
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T05:42Z
blocked: waiting for the owner's answer
waiting: the owner
priority: high
---

## Goal

The owner, 2026-12-28, through the lead coordinator:

"where is the per-app tmp dir. I thought it would be in user/applications/<id>/tmp. But apparently it's elsewhere? Also, it gets deleted on every app close. Would that be too aggressive compared to other OSes? Get me a task in my inbox to discuss this."

An app from a store has two places today. `~/apps/<id>/tmp` is on disk and is what `TMPDIR` names (D513, T756): emptied at sign-in, and files untouched for 30 days go.

`/tmp` in its sandbox is private and in memory, Flatpak's own way: empty again at the app's next start. Which one an app uses is up to the app.

## Choice

How long should the temporary files of an app stay, and in one place or two?

Apps write temporary files while they work: a half-finished export, part of a download, the undo steps of a large picture. You asked on 28 December where they are, and whether deleting them at every close is too strict.

**How it is today, for an app from a store:** there are two places, and the app picks one without telling you.

- **The app's own folder, on disk:** `apps/<app>/tmp` in your account's folder, the place you remembered. An app that asks the system for a temporary folder gets this one. It is not emptied when the app closes. It is emptied when you sign in, before any app starts, and a file that nothing touched for 30 days is deleted.
- **`/tmp`, in the computer's memory (RAM):** some apps do not ask and write to the old, fixed place `/tmp`. Each app gets a private one, and it is empty again the next time the app starts. This is most likely what you saw, but we have not checked it. It is also small: about 3 GB on a computer with 32 GB of memory, shared by all your open apps.

**Other systems:** on a Mac and on most Linux systems, temporary files stay after an app closes or crashes. They go at a restart, or after some days without use. Windows leaves most of them until somebody cleans up.

**The same with every choice:** no app from a store sees another app's temporary files, and they are in no backup and not in the file history.

**What you decide** is what happens with the second place:

a) One folder for both, on disk, with the rule that the first already has. Whatever way an app takes, its files are in `apps/<app>/tmp`, stay when it closes or crashes, and go at your next sign-in or after 30 days. The other side: files that an app forgets take room on your disk until then, and private ones, such as a picture you had open, stay there as long.

b) One folder for both, on disk, emptied each time the app starts. Nothing forgotten stays for long, and there is room for large files. The other side: after a crash the app finds nothing to go on from. This would be stricter than today for the apps that ask the system.

c) As it is. Nothing to build. The other side: an app that uses `/tmp` can run out of room with a large picture or video, and after a crash its files there are gone.

**An example:** a photo app writes 5 GB of undo steps to `/tmp` and crashes. The disk has 100 GB free. With a) they fit, and are still there when you open the app again; whether it uses them is up to the app. With b) they fit, and are gone when you open it again. With c) they do not fit on a computer with 32 GB of memory, and the app's work fails.

I lean to a): it is closest to what a Mac and most Linux systems do, and it is one rule instead of two. For a) and b) we change Flatpak, the part of the system that starts apps from a store. Neither has been built or tried yet, and we have not counted how many apps use `/tmp`.

1. One folder on disk: emptied at sign-in, or after 30 days unused
2. One folder on disk: emptied each time the app starts
3. As it is: two places

Lean: 1

## Done when

- [ ] The owner has chosen where an app's temporary files are and how long they stay
- [ ] The choice is a decision record that refines D513, and specs/03-app-model.md sections 4.4 and 4.6 and os/docs/apps.md say the same
- [ ] If something changes, an image test shows it for an app from a store: both places, after a close, after a crash and after a sign-in

## Log

- 2026-12-29T05:12Z asked: How long should the temporary files of an app stay, and in one place or two? Apps write temporary files while they work: a half-finished export, part of a download, the undo steps of a large picture. You asked on 28 December where they are, and whether deleting them at every close is too strict. **How it is today, for an app from a store:** there are two places, and the app picks one without telling you. - **The app's own folder, on disk:** `apps/<app>/tmp` in your account's folder, the place you remembered. An app that asks the system for a temporary folder gets this one. It is not emptied when the app closes. It is emptied when you sign in, before any app starts, and a file that nothing touched for 30 days is deleted. - **`/tmp`, in the computer's memory (RAM):** some apps do not ask and write to the old, fixed place `/tmp`. Each app gets a private one, and it is empty again the next time the app starts. This is most likely what you saw; we have not checked it with that app. It is also small: about 3 GB on a computer with 32 GB of memory, shared by all your open apps. **Other systems:** on a Mac and on most Linux systems, temporary files stay after an app closes or crashes. They go at a restart, or after some days without use. Windows leaves most of them until somebody cleans up. **The same with every choice:** no app from a store sees another app's temporary files, and they are in no backup and not in the file history. **What you decide** is what happens with the second place: a) One folder for both, on disk, with the rule that the first already has. Whatever way an app takes, its files are in `apps/<app>/tmp`, stay when it closes or crashes, and go at your next sign-in or after 30 days. The other side: files that an app forgets take room on your disk until then, and private ones, such as a picture you had open, stay there as long. b) One folder for both, on disk, emptied each time the app starts. Nothing forgotten stays for long, and there is room for large files. The other side: after a crash the app finds nothing to go on from. This would be stricter than today for the apps that ask the system. c) As it is. Nothing to build. The other side: an app that uses `/tmp` can run out of room with a large picture or video, and after a crash its files there are gone. **An example:** a photo app writes 5 GB of undo steps to `/tmp` and crashes. The disk has 100 GB free. With a) they fit, and are still there when you open the app again; whether it uses them is up to the app. With b) they fit, and are gone when you open it again. With c) they do not fit on a computer with 32 GB of memory, and the app's work fails. I lean to a): it is closest to what a Mac and most Linux systems do, and it is one rule instead of two. For a) and b) we change Flatpak, the part of the system that starts apps from a store. Neither has been built or tried yet, and we have not counted how many apps use `/tmp`. (1: One folder on disk: emptied at sign-in, or after 30 days unused; 2: One folder on disk: emptied each time the app starts; 3: As it is: two places)
- 2026-12-29T05:13Z reworded: How long should the temporary files of an app stay, and in one place or two? Apps write temporary files while they work: a half-finished export, part of a download, the undo steps of a large picture. You asked on 28 December where they are, and whether deleting them at every close is too strict. **How it is today, for an app from a store:** there are two places, and the app picks one without telling you. - **The app's own folder, on disk:** `apps/<app>/tmp` in your account's folder, the place you remembered. An app that asks the system for a temporary folder gets this one. It is not emptied when the app closes. It is emptied when you sign in, before any app starts, and a file that nothing touched for 30 days is deleted. - **`/tmp`, in the computer's memory (RAM):** some apps do not ask and write to the old, fixed place `/tmp`. Each app gets a private one, and it is empty again the next time the app starts. This is most likely what you saw, but we have not checked it. It is also small: about 3 GB on a computer with 32 GB of memory, shared by all your open apps. **Other systems:** on a Mac and on most Linux systems, temporary files stay after an app closes or crashes. They go at a restart, or after some days without use. Windows leaves most of them until somebody cleans up. **The same with every choice:** no app from a store sees another app's temporary files, and they are in no backup and not in the file history. **What you decide** is what happens with the second place: a) One folder for both, on disk, with the rule that the first already has. Whatever way an app takes, its files are in `apps/<app>/tmp`, stay when it closes or crashes, and go at your next sign-in or after 30 days. The other side: files that an app forgets take room on your disk until then, and private ones, such as a picture you had open, stay there as long. b) One folder for both, on disk, emptied each time the app starts. Nothing forgotten stays for long, and there is room for large files. The other side: after a crash the app finds nothing to go on from. This would be stricter than today for the apps that ask the system. c) As it is. Nothing to build. The other side: an app that uses `/tmp` can run out of room with a large picture or video, and after a crash its files there are gone. **An example:** a photo app writes 5 GB of undo steps to `/tmp` and crashes. The disk has 100 GB free. With a) they fit, and are still there when you open the app again; whether it uses them is up to the app. With b) they fit, and are gone when you open it again. With c) they do not fit on a computer with 32 GB of memory, and the app's work fails. I lean to a): it is closest to what a Mac and most Linux systems do, and it is one rule instead of two. For a) and b) we change Flatpak, the part of the system that starts apps from a store. Neither has been built or tried yet, and we have not counted how many apps use `/tmp`. (1: One folder on disk: emptied at sign-in, or after 30 days unused; 2: One folder on disk: emptied each time the app starts; 3: As it is: two places)
- 2026-12-29T05:42Z priority: high
