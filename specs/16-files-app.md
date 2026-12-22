# 16. The Files app

The file manager of the desktop. It does not exist yet beyond a prototype (`kit/apps/prototypes/files`, used to prove the app framework); this file holds what the owner has required of it, for when it is built.

## Decided

- **Nothing is hidden (D90, owner, 2026-12-17).** "No concept of hidden files. The user should feel in control and always see what's there." No dot-file rule, no setting, no key. Record: [D90](../decisions/D090-the-files-app-has-no-hidden-files.md).
- **Opening a folder is instant (D91, owner, 2026-12-17).** "As much as possible we should aim for instant load time when opening a folder. That will be done through heuristics to preload the content of folders, and register file watchers to update that cache while we maintain it. This should also be the case when no Files window are visible, so that opening a window is always INSTANT." Record: [D91](../decisions/D091-opening-a-folder-is-instant.md).
- **Its keyboard shortcuts follow Finder's** (D63; compared on the macOS test VM in task T081).
- **It may run with no window open, unseen (owner, 2026-12-17).** "The "nothing runs unseen" rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE." So the folder cache of D91 can be kept by the Files app itself or by a service of the desktop, with no indicator (D85's refinement).

Decided elsewhere and binding here: the file manager shows a user's `user` folder as Home (`04-state-model.md`); a selected file can be seen at once without opening an app (Quick Look, D168, task T102); earlier versions of a file or folder are shown from snapshots and backups (`09-agent-safety-snapshots.md`, `20-backup.md`).

## The owner's leaning, not decided

- A containerized app's home goes inside that app's own data folder ("For flatpak apps, I think we'll put their home inside the folder mounted in their own app data or something"), so that what an app writes to its home is not among the user's files. It is the app model's to settle (Q205, with the OS coordinator).

## Open

- **Cloud storage (Q209).** The owner included Files in the [adapter discussion](19-adapters.md) on 2026-12-21. How other apps open a cloud item, offline access and the scope of backups remain open.
- **Q205:** what "nothing hidden" means for programs that write dot-files to a home, in and out of containers, and whether it covers the other places files are shown.
- **Q206:** the folder cache: heuristics, budget, what is cached, where it lives and what keeps it with no window open (within D86; D85 does not apply to our own system apps), and how "instant" is measured.
- **Q31** (the OS coordinator's): whether `apps` and `config` show in the file manager. D90 bears on it: nothing is hidden where the Files app shows a folder.
