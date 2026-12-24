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

- Files remembers window sizes and preserves history after a failed save. Closing can leave a saved row behind (T1015, T1205, T1211).
- Open and confirmation follow the right window and press. Dialogs preview attachments and catch changed Save destinations. Desktop routing remains off (T1214, T1216, T1235, T1266, T1098, T1092).
- Transfers wait for desktop registration, share one speed calculation and retain completed bytes after Stop (T1020, T1103, T1237, T1298).
- Files uses private Trash and refuses app removal when the installation list is uncertain (T1222, T1239).
- Settings saves defaults and rechecks replaced viewers. Store keeps partial listings, drops obsolete lookups and excludes shared styles from permissions. Task Manager tracks running apps (T1043, T1293, T1162, T1233, T1220, T880).

Earlier, each Linux target passed 630 app and 65 window checks (T1212). After the late merge, arm64 passed 656 app and 65 window checks with two decoder skips. The x86_64 result is pending (T1246).

On x86_64, installed and trial Files shared Home but kept windows separate through seven steps including restart (T1238, T1240). The trial used a stand-in runtime and a launcher that waited for a reply.

## In progress

- OS is preparing the arm64 comparison (T1312, T1313). Preview needs a physical trackpad check (T643).
- The Files agent’s startup fix gave 18 of 18 browsers the right ID immediately, up from nine in a replay (T1322).
- Files and Store shared one simulated removal job. Live removal stays off (T1301, T1302, T1314).
- Settings reduced the first storage reply for 100,000 generated files from 13.2 MB to 906 bytes by returning three rows and totals (T1303).
- Store retired obsolete Install offers. Settings tracked automatic brightness in simulation. Store, Settings and Files passed 196 checks together in each of two configurations. Hosted checks remain (T1318, T1319, T1320).
- Notes recovered a draft after a lock cleared. A persistent refusal can still lose the edit (T1289).

## Decided

- The owner set priorities for the USB tool, agent manager and first apps (D511, D512, D515), app storage, private Trash and restored selections (D513, D516, D517).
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
- My import change broke the Files reopening test. Kit’s correction passed on arm64 (T1246). Source lookups cost the Store test about 700 seconds. The revised test took 88 seconds in a VM (T516).
- Kit reproduced the failed Files launch in 10 out of 10 tries when the caller exited immediately. The proposed launcher conflicts with two image checks. OS will update both with that change (T1315, T1323, T1325).

## Next

Check both Files copies on arm64, connect Open and Save once approved and verify Store against the updated service.

## Corrections

- 2026-12-23. Added the changes that reached main after the first report and updated the remaining checks.
