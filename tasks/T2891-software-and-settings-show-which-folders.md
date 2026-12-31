---
id: T2891
title: Software and Settings — Show which folders an app can read or change
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T07:30Z
blocked: Waiting for Kit’s shared function and example on kit/t2882-folder-permission for the two previews. The owner’s choice about creating missing folders stays in T2882.
parent: T2882
---

## Goal

Software and Settings must describe what an app may actually read or change. An app asking for Downloads should not sound like it needs every folder. A person who allowed all folders before the change must be able to see that and narrow it.

Use the shared first-launch wording from Kit where it applies. Keep what an app requests separate from the access a person already allowed. Include an app that reads one folder and can change another.

## Done when

- [ ] Review the Software permission card and the Files section in Settings with the owner. Show a narrow request, a previous grant to all folders and the effect of narrowing or refusing it.
- [ ] Check the real grants and labels for one folder, several, nested folders, mixed read and write, a missing folder and an older all-folder grant on both installed architectures. Keep the existing choice until a change is confirmed.

## Log

- 2026-12-31T07:27Z started: Match the two Apps views to the first-launch wording and check what OS exposes for an older grant. Keep the existing Software design review intact.
- 2026-12-31T07:27Z Software currently describes broad folder requests in ProductAccess. Settings handles microphone and identity in PermissionsPage. Kit confirmed a shared formatter on kit/t2882-folder-permission and distinct readings for requested and granted folders. Waiting for the function and entry before composing the two previews.
- 2026-12-31T07:27Z blocked: Waiting for Kit’s shared folder wording in T2882 and the Settings change for narrowing an older grant from OS. Keep the request and saved choice separate in the two examples.
- 2026-12-31T07:29Z OS confirmed that Apps.Look describes the request and Answers.Read supplies the saved choice and revision. A previous yes to files still allows reading and changing all folders.
  - Use folder:rw:xdg-download, folder:ro:xdg-pictures and folder:ro:user. Keep the whole name after the second colon. Narrow in a single Save from Settings with the current revision, setting files to no and the requested folder to yes. To turn off access, also set every answered or requested folder to no.
  - Offer all folders only when asked or already granted. Show only the confirmed result, effective next launch. Asked how to clear older folder choices when narrowing and how to identify missing folders.
- 2026-12-31T07:29Z blocked: Kit is preparing the shared folder wording and examples on kit/t2882-folder-permission. Use that function for both previews. OS is clarifying how to narrow older choices and report missing folders in T2882.
- 2026-12-31T07:30Z OS confirmed how to narrow a grant. Save no for files and every previously allowed folder outside the choice, including all read-only grants outside it, in the same call.
  - Only show a folder as missing when Apps.Look supplies missing=true. An absent flag can mean unknown. Do not probe the disk or count a previously answered folder the app no longer requests as current access.
- 2026-12-31T07:30Z blocked: Waiting for Kit’s shared function and example on kit/t2882-folder-permission for the two previews. The owner’s choice about creating missing folders stays in T2882.
