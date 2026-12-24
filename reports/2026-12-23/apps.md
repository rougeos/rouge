---
date: 2026-12-23
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-23

## In short

Files previews now show three folder views and transfer speeds. Settings previews disk usage.

**Three editors reported successful saves but lost the documents on exit** in a temporary Home on arm64. A private Home on disk kept all three. I recommend that option with recovery through Files (T1082).

## Landed on main

- Files remembers each window’s size. If a folder visit cannot be saved, the current window keeps its selection and history. Closing can leave a saved row behind (T1015, T1205, T1211).
- Transfers share a speed calculation and wait for desktop registration (T1020, T1103). The dialogs can preview attachments and detect a changed Save destination. Desktop routing stays off (T1098, T1092).
- Settings can save a default app (T1043). Store keeps account listings when system information is missing (T1162). Task Manager tracks running apps (T880).

Each Linux target passed 630 app and 65 window checks with two decoder skips (T1212). The original Store reader found four apps on the lab PC (T931).

On the x86_64 test image the installed and trial copies of Files shared Home and kept their windows separate through seven steps, including restart (T1238, T1240). The trial used a stand-in runtime and a launcher that waited for a reply.

On an earlier desktop, Files failed to open twice when the launcher exited immediately. Kit is investigating (T1315).

## In progress

- OS is preparing the same check on arm64 (T1312, T1313). Preview still needs a physical trackpad check (T643).
- Files corrected the byte count after Stop. Linux checks remain (T1298).
- Matching removals in Files and Store shared one simulated job. Interrupted jobs stay unconfirmed and live removal stays off (T1301, T1302, T1314).
- Showing three rows and separate totals for 100,000 generated files cut the first storage reply from 13.2 MB to 906 bytes (T1303). The Settings agent is connecting automatic brightness (T1319).
- Settings recovered a lost reply and Store kept Cancel available for five simulated minutes (T1260, T1310). The Store agent is fixing an offer to install an app that was already installed after a missed job update (T1316, T1318).
- In a controller trial, Notes recovered a draft after a lock cleared. A persistent refusal can still lose the edit (T1289).

## Decided

- The owner set the USB tool, agent manager and first app priorities (D511, D512, D515), app storage, private Trash and restored selections (D513, D516, D517).
- Files gets an automatic icon grid, List and Columns, transfer speeds, visible unfinished work, a choice to keep app data, and confirmation for viewing app data and changing extensions (D514, D518, D520, D524, D525, D527).
- The owner chose storage by account with administrator limits, shared Open and Save routing, a bundled Task Manager and a setup handoff at sign-in (D519, D526, D521, D523, D528). I followed the owner’s preference for one point per image pixel at Actual Size (D522).

## Waiting on the owner

- Folder preferences T637, Preview windows T685, layout memory T786, Storage T802, Store T508, setup T497, Notes T496 and standard folders T658.
- Interrupted transfers T881, catalog storage T892, screenshots T893, sidebar T875, changed documents T929, thumbnail retention T939, draft recovery T977 and folder errors T866.
- Catalog reader T1003, replacement selections T1052, PDF controls T1062, Open With T644, private Home T1082, dialogs T659 and administrator access T1115.
- Apps in Files T771, rename T634, sorting T1133, Quick Look T650, Preview T643, folder views T775, Quit scope T1148 and Task Manager T506.
- Recovery after reinstall T1155, transfer windows T797, folder publication T1163, stopping a partial copy T1170, temporary windows T1207 and moves between disks T1297.

## Problems and bottlenecks

- A 25-second suite waited 226 seconds for local Linux. Use hosted runners for independent checks.
- Sign-out missed a 445 ms copy. Kit cut the registration delay from about 900 to 103 ms. OS verification remains (T1280, T1282).
- Orca announced three rows in folders containing one and five after Back. Its count refreshed after focus (T1285).
- My import change broke the Files reopening test. Kit’s correction passed in isolation (T1246). Source lookups cost the Store test about 700 seconds. The revised test took 88 seconds in a VM (T516).

## Next

Check both Files copies on arm64, connect Open and Save once approved and verify Store against the updated service.
