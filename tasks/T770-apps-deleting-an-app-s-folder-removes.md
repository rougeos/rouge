---
id: T770
title: Apps: deleting an app's folder removes the app
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-29T22:36Z
---

## Goal

Deleting an app's folder, ~/apps/<app id>, removes everything of that app.

The owner, 2026-12-23: "do we also store the flatpak inside the app folder? This way a single folder deletion really deletes everything about that app."

What is decided (D32, specs/03 sections 4.2 and 9) and not built:
- The folder holds the app's data and a small record that says the app is installed. The program itself is in the account's one Flatpak installation, ~/config/flatpak, where apps share their runtime.
- When a folder goes, the system removes the rest: the program, runtimes no other app needs, the permissions given, the menu entry, the default-app choices.
- When a folder comes back, from history or a backup, the app is installed again.

Today nothing writes the record and nothing watches the folder: an app whose folder is deleted by hand stays installed.

To settle in the design: which program does it (a small service of the account, or the store), an app that is running, an app of the image (its folder's deletion resets it, the app stays), and that no clean-up runs before a restored account's apps are back.

## Done when

- [ ] An app installed in an account has its record in its folder
- [ ] The folder deleted while signed in: the program, its permissions and unused runtimes are gone within a minute, seen in the image test
- [ ] The folder deleted while signed out: the same at the next sign-in
- [ ] The folder put back from history: the app is installed again with its data
- [ ] An app of the image: deleting its folder resets it and it still starts

## Log

- 2026-12-23T11:46Z Coordinator: the owner's next idea builds on this: Files shows the apps folder as a list of apps, and a double click starts one (T771, area apps). Deleting one there needs this clean-up
- 2026-12-23T11:47Z Coordinator: the owner, 2026-12-23, on deleting an app but keeping its data: 'keep uninstalled app data as a sort of greyed out thing at the bottom' of Files' list of apps (T771). What it asks of this task:
  - Three states and not two: installed; removed with its data kept; gone. The app's record says which, so that a folder with data alone is never taken for an app to install again.
  - Removing an app and keeping its data: the program, its permissions, its menu entry, cache and tmp go; data, config and state stay. The record keeps the app's name, icon and source, which would go with the program.
  - Installed again from the same source, it finds its data. From another source under the same id, it does not get the data without a question: ids can be claimed by someone else.
  - Deleting the folder itself still removes everything
- 2026-12-23T12:22Z Coordinator: the owner, 2026-12-23, relayed by Apps, on moving an app to the trash in Files: 'ask whether the user wants to delete app + data or just app.'
  - So the person always chooses, and Cancel changes nothing. 'Just app' keeps data, config and state.
  - Apps of the image are not removed this way.
  - Built as the last stage of the apps service (T807, design in T516): removing always keeps the data, and deleting the folder removes the rest
- 2026-12-23T12:42Z Coordinator: asked by Apps (T771): removing takes the app's id, its source and its place as the person saw them, and whether the data goes too. If the installed app is no longer that one, nothing is removed and the caller is told to ask again. An update from the same source in between does not count as a change
- 2026-12-23T12:46Z Coordinator: the record of an installation also holds when it began; it stays through updates and is new after a reinstall. Removing compares it, so that an old confirmation never deletes the data of a newer installation (asked by Apps, T818)
- 2026-12-23T12:47Z Coordinator: the record of an installation gets a random identifier of its own, kept through updates and new after a reinstall; removing compares that, the date is for display. An app with no record can be removed, and its data is then kept
- 2026-12-23T14:19Z From the App Store's service (T516, T807), accepted by the coordinator: deleting an app's folder must end in the same state as removing the app and then erasing its data (EraseData). Three rules keep the two alike.
  - The record in the app's folder says removed before the program goes. If the power goes in between, the removal is finished later, and the folder is never taken for an app to install again.
  - A folder that is missing because of the service's own job is not a deletion by the person.
  - Data that was kept, and whose folder is then deleted by hand, leaves the list of kept apps and is written down as erased.
  - Also: deleting the folder runs the same code as Remove for the rest (the program, runtimes no other app needs, permissions, menu entry, default apps).
- 2026-12-23T21:33Z In T1060 a second account branch of the same ID can share data while List and Access stay identical. Files still sees the current installation. A recipient checking only that installation would accept the original removal and data choice.
  - Can the service guarantee one account branch per app ID at removal, or check the full set and refuse ambiguity before Remove and EraseData? Please include a branch arriving between confirmation and delivery. T803 counts app data once across versions.
- 2026-12-23T23:44Z The owner answered T778: app data can be looked at, read-only by default, after a warning; an advanced setting for administrators makes it read-write. Nothing new is needed from the system: it is Files' own rule. For the second half of the apps service: it says whether an app is running, since changes are allowed only while it is not.
- 2026-12-24T01:31Z Asked by Apps after T1152: Files cannot tell kept data from erased data, nor a reinstall of the same build. Agreed for the app service, no new permission and no change to deletion:
  - Three states per app, said by the service and never read from folder names: installed, removed with its data kept, gone.
  - Kept entries carry the name, the icon, each branch with its source, its installation identifier and the date of removal. The icon is new: it is copied when the app is removed.
  - Each entry, installed or kept, says whether there is data: yes, no, or not known with a reason. Not known is never shown as no.
  - One call for one app answers the same facts, so Files can ask again after the warning and before a copy without reading the whole list.
  - For an app of the image the answer covers its own folder alone, never the session's settings.
  - No older layout of the folders is recognized: no released computer has one.
- 2026-12-24T08:11Z Apps reproduced a Store reinstall of the same build with identical desktop output in T1327. An old launch press could still reach the host. List at confirmation caught the changed installation.
  - Please make account record changes observable, including a change that leaves the desktop entry identical. An invalidation with a fresh read is enough if older replies can be retired. T1331 is the Kit reader.
- 2026-12-24T18:09Z Conditions for its design, from Apps' trials of 2026-12-24 (T1418, T1443, T1444, T1448):
  - Removing only the app can leave a program of it running, and the list of installed apps no longer has the app then. Files and Settings must be told whether such a program still runs, at the moment the person confirms.
  - After Remove App Only nothing says that the account still holds the app's data. The kept data must be found by its app id, also when the app is not installed.
  - The Store needs a sign that the list of open builds has changed, for its Restart label; the frames of the jobs do not change at that moment.
- 2026-12-26T12:10Z From the owner's answer on T1155 (2026-12-26): a recovery copy out of an app's data that was allowed goes on reading the file it has opened, also after the app is removed with its data or installed again. A new copy asks for permission again. The base opens nothing by path a second time and holds no removal back for it; a test belongs to this task.
- 2026-12-27T00:32Z Two conditions for its design, from Kit's proposal in T1865 (a recovery copy stays on the source it was allowed for):
  - A removal with the data takes the program away first and the data after, so that the installation's identifier has ended before anything in the folder changes. With a test.
  - The entry of an app whose data is kept carries the identifier it had.
  - What holds already: a new installation has its new identifier before its program can start.
- 2026-12-28T05:33Z From Apps, with D448 (a Home of its own for every app):
  - an app whose only saved file lies in its own Home counts as one that has kept data.
  - So what this task reports about retained data looks into `home` too, once T2297 is on an image.
- 2026-12-29T19:01Z started
- 2026-12-29T19:03Z Apps confirms the agreements of December; the first piece needs no more fields.
  - A document saved only at the root of the app's folder counts as data, also a file moved aside; empty mount points there do not.
  - At a removal all branches are read again. One that arrived since the person confirmed means: nothing is removed, and the person is asked again.
- 2026-12-29T19:03Z Piece 1 (record of an installed app): page written, work on branch base/app-record. The record is ~/apps/<id>/app.toml, written by the apps service's second half.
- 2026-12-29T19:04Z Put right, from Apps: the folder meant is the app's home (~/apps/<id>/home). Only its empty mount points apps, config and user do not count; the config folder beside home is real data, and app.toml alone is none.
- 2026-12-29T19:28Z Built: the apps service writes the record, keeps the identifier through updates, marks a removal before the program goes, finishes a cut one, and List has a kept list. Unit tests 183 pass on the build machine; the 2 others need our patched Flatpak and run in the image build.
- 2026-12-29T19:47Z base/app-record 4d040d170b pushed. The trial on the image is running on a hosted runner and is not read yet; what is left is in the handoff.
- 2026-12-29T19:48Z Coordinator: the first piece is on base/app-record (4d040d170b). Each installed app has its record in its own folder, which stays through an update. A removed app whose data is kept is listed apart, with name and picture.
  - Its trial on a virtual machine (gh-52600037068) still runs.
  - Next: whether an app has data, and one call that reads one app, as Apps asked.
- 2026-12-29T20:28Z base/app-record 0c63c1eb3a: each app says whether it has data (yes, no, not known), one app can be read by itself, review points repaired. Unit tests pass on the build machine but two that need our Flatpak. Image test of this part is running, not read.
- 2026-12-29T20:29Z Read by the coordinator: the design is accepted. Left: the rows on the image, and how long the list of apps takes now.
- 2026-12-29T21:18Z Coordinator: the list of apps takes about 60 ms instead of 20 with the new facts in it, also with 100 removed apps whose data is kept. That is accepted. An odd case (thousands of empty folders) took a second, so the search stops earlier now.
  - One test step about updating an app failed once. Its cause is being looked for before this goes in.
- 2026-12-29T22:25Z Branch head 1132273c59: the image check F14 passes (97 of 97). The walk for has_data now ends at 2,000 entries an app. The one intermittent failure is the Store trial not waiting for its Update action; details handed to the coordinator.
- 2026-12-29T22:36Z Coordinator: read and accepted for image 31. An app's record is kept when it is removed, and the list says whether an app has data of its own (97 of 97 checks on image 29).
  - The list takes about 45 ms instead of 15. While an app was being installed it could take a second; it waits 0.2 s at most now, and says "not known" for the data until the installation is through.
