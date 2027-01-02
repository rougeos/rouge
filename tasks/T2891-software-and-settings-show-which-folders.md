---
id: T2891
title: Software and Settings — Show which folders an app can read or change
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-02T11:23Z
parent: T2882
preview: canvas kit/t2891-first-run: Prototypes/Settings/Folder access: new folders and long names; Prototypes/Settings/Folder access: eight folders, the list scrolls; Prototypes/Settings/Folder access: Try it; Prototypes/Settings/Folder access: the dialog, every case; Prototypes/Settings/Folder access: an app’s page, an older yes; Prototypes/Settings/Folder access: an app with two folders; Prototypes/Settings/Folder access: an app that asks for no folder
priority: high
---

## Goal

Software and Settings must describe what an app may actually read or change. An app asking for Downloads should not sound like it needs every folder. A person who allowed all folders before the change must be able to see that and narrow it.

Use the shared first-launch wording from Kit where it applies. Keep what an app requests separate from the access a person already allowed. Include an app that reads one folder and can change another.

## Thread

- 2026-12-31T07:42Z agent, iteration 1: Can you tell which folders the sample app Paper Trail can use?
  - Click Open Preview in this task. All changes in the preview are simulated.
  - The “Downloads request” tab shows what Paper Trail asks for before installation. It wants to see and change files in Downloads.
  - Click “Folder access in Settings” at the top. In this example you installed Paper Trail earlier and allowed all folders. Compare “Requested” with “Allowed”.
  - Next to Paper Trail, click “All Folders” and choose “Requested Folders Only”. Look for “Requested and Allowed” above Downloads. Then open the same menu and choose “No Access”.
  - Your turn: Is it clear what you’ve allowed at each step?
- 2027-01-01T21:48Z owner: The store page is still terrible. We need a different task (if it doesn't already exist) to just improve the store page. I don't want to fix it as part of this project.
  - The dialog that needs to be updated as part of this task is the first run dialog, that I'm not seeing.
  - The settings page is also bad:
  - 1. I can't review this in isolation, I need to see the real settings around, and the flow to get here.
  - 2. To busy, too much text, too many fonts.
- 2027-01-01T21:50Z agent, state: Understood. Software’s page comes out of this task and gets its own. Here you’ll get the dialog at the first start, and Settings as the whole window with the way to the page, with much less text.
- 2027-01-01T23:56Z agent, iteration 2: Is folder access right like this, from an app’s first start to its page in Settings?
  - In Open Preview, start with “Try it”: a desktop where you can go the whole way.
  - Press Photos in the dock. This is the dialog at an app’s first start. It names the folders in one line, with one switch.
  - Press Open, then Settings in the dock, Apps, and Photos. Folder access is the one row “Your Files”, in the real Settings window.
  - Above the desktop you can choose what the app asks for. “Older yes to all folders” shows an app that you allowed everything before: there you can narrow it to Downloads.
  - The explaining texts are gone, and the row looks like the others on the page. Software’s page for an app is not part of this any more. It is drawn anew in T3124.
- 2027-01-02T08:59Z owner: That's better.
  - Dialog could be a bit bigger, so that it doesn't feel too cramped.
  - Also it should be standard window material, like all dialogs.
  - For the folders in the dialog, I think we could have one row per folder.
  - For the settings, I don't think the dropdown is the correct interaction. Let's try something where we can add/remove, like for the Dev Env folders.
- 2027-01-02T09:01Z agent, state: Understood, working on all four: a roomier dialog in the standard window material, one row for each folder, and in Settings a list where you add and remove folders, as for development environments.
- 2027-01-02T09:14Z agent, iteration 3: All four are in. Is this right, and may you give an app a folder it never asked for?
  - The dialog is wider, with more space, and shown on the see-through window material over a wallpaper. On the real desktop the material also takes the wallpaper’s tint.
  - Each folder has its own row and switch. A folder you don’t have yet says “This folder will be created”.
  - In Settings, folders are a list: remove with the button at the right, add with “Add…”. What opens there is only a stand-in for the system’s folder dialog.
  - To go the whole way, start with “Try it” and press Photos in the dock.
  - Your choice: “Add offers” above the preview shows both ways. “Any Folder” lets you give an app any folder inside your files, also one it never asked for. No app can get that today; it is about one system image of work. “Only Removed Ones” just brings back what you took away, and needs nothing new. I would go with Any Folder, as it works like the environments’ folders. Some apps won’t notice such a folder until you go to it in their Open dialog.
- 2027-01-02T09:50Z owner: I'm not the biggest fan of the language, I think read and write would be the standard here.
  - Settings work.
  - Since we made the dialog wider, let's also make it just a little bit taller: a little more space above/under the app details (after title, before permissions).
- 2027-01-02T09:52Z agent, state: Settings stays as it is. Changing the words to read and write, and giving the app’s details a little more room. A few minutes.
- 2027-01-02T09:53Z agent, iteration 4: Both changes are in. Is the dialog right now?
  - The words are “Read and write files in Downloads” and “Only read files in Documents”, in the other languages too.
  - There is a little more space above and below the app’s details.
  - Settings is unchanged, as you said it works.
  - One thing I’d rather not guess: may you give an app a folder it never asked for (“Any Folder” above the preview)? Yes means about one system image of work. No means that “Add…” only brings back folders you removed. I would say yes.
- 2027-01-02T09:56Z owner: - Let's make sure the list can scroll after a certain number of folders.
  - We need the case where instead of Video it's going to be Video/AppName, and what happens if that name is long (it can't go 2nd line if you're already taking it, so ellipsis probably). Do we need the 2nd line? The permission could just be "Create folder X" (and implying read/write).
- 2027-01-02T09:58Z agent, state: All three make sense. I’m drawing: a list that scrolls after a certain number of folders, “Create folder Videos/…” on one line, and the same with a long name.
- 2027-01-02T10:01Z agent, iteration 5: You were right, the second line isn’t needed. All three are in; is the dialog right now?
  - A new folder is one line: Create folder “Videos/Photos”. It means read and write.
  - A long name ends in an ellipsis, and the place always comes first: “Videos/Photos and recordings…”. Resting the pointer on it should show more of the name; I have not tried that with a real pointer. Every folder row works like this now, not only new ones.
  - Six rows are shown whole. From the seventh on the list scrolls, and half a row at the edge shows that there is more.
  - The quotation marks stay around any name the app made up, so that it can’t pass for our own words. Videos alone has none.
  - The first two pages of the preview show these cases.
  - Still open: may you give an app a folder it never asked for (“Any Folder” in Try it)? I would say yes; it is about one system image of work.
- 2027-01-02T10:03Z owner: We don't need "Only read". Just Read.
- 2027-01-02T10:06Z agent, state: Right, just Read. Changing it everywhere the words appear.
- 2027-01-02T10:08Z agent, iteration 6: It says “Read files in Documents” now, everywhere. Anything else on the dialog, or is the design right?
  - Still open: may you give an app a folder it never asked for (“Any Folder” in Try it)? I would say yes.
- 2027-01-02T10:26Z owner: Yes. And design is good. Ship it!
- 2027-01-02T10:29Z agent, state: The design is settled, and you may give an app any folder. I’m building it: the dialog and the app’s page first; a folder that the app never asked for needs a change in the system, about one image more.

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
- 2026-12-31T07:35Z unblocked: Kit sent the shared function in eac0161d8c. Building the Software request and the Settings choices as one local design round with sample data.
- 2026-12-31T07:36Z The two previews use the same sample apps. Paper Trail requests only Downloads but has an older grant to all folders. Frame Studio can change files in Downloads and only read Documents.
  - Kit will display Projects and nested names as OS sends them. Pass the folder list to the shared function unchanged. An absent list with a files request means all folders. Handle no request and no access separately.
- 2026-12-31T07:36Z Settings reads Apps.Access for the installed build. Look can return a different build from the source and needs the network. Asked OS and Kit to confirm that Access also returns which folders are requested and missing.
- 2026-12-31T07:37Z OS confirmed the installed request comes from Apps.Access. Both Access and Look will return folders beside asks, with missing for a folder the system could not find. Read either response for its own build only.
- 2026-12-31T07:37Z Settings will use the App Permissions page with a sample controller. The saved choice stays visible during a change. An older grant to all folders can be kept, narrowed or turned off.
- 2026-12-31T07:37Z Software’s product page reads the package’s first-open questions separately from installed access. Its current report has a files question without the folder list.
  - The preview will supply the folders on the offered build only. Existing live reports and the separate T508 review stay unchanged.
- 2026-12-31T07:38Z Kit is adding readers for both reports and the conversion between saved answers, a folder choice and one Save. The previews use the updated formatter at 281e2a4b00. Software needs the request alone. Asked OS to keep details of missing folders with Settings.
- 2026-12-31T07:40Z Software’s sample product pages draw in light and dark. Paper Trail names Downloads. Frame Studio adds a separate line for viewing Documents. Folio lists the four folders below the count.
  - All three say that the person decides when opening the app for the first time. The preview uses made-up reports and a sample Library.
- 2026-12-31T07:40Z Settings drew both sample apps in light and dark. The page shows Requested and Allowed separately for Paper Trail and combines them for Frame Studio, whose saved choice matches its request.
- 2026-12-31T07:40Z OS accepted the narrower response. Look never reports a missing folder. Only Settings needs that detail from Access. Both still name the requested folders.
- 2026-12-31T07:40Z Software’s type check passed. Reviewed all three off-screen pictures in both themes and handed them to the Apps coordinator.
  - The preview leaves the live service and T508 unchanged. Real grants and missing folders remain for the next phase.
- 2026-12-31T07:41Z Settings preview is ready for the coordinator in Folder access in Settings. The Settings type check passed and both themes rendered offscreen.
  - Choosing Requested Folders Only or No Access removes the old All Folders option. The change is simulated. Installation and service checks await the design round.
- 2026-12-31T07:42Z preview: canvas kit/t2891-folder-access: Apps/Software/Downloads request; Apps/Settings/Folder access in Settings; Apps/Software/Mixed folder request; Apps/Software/Request for four folders
- 2026-12-31T07:42Z I checked the four entries together in light and dark at d2f370ec0c. Paper Trail requests Downloads while Settings shows its older all-folder choice. Frame Studio separates reading from making changes. Folio lists all four folders.
  - Both apps passed type checks. I checked the initial pictures and read the sample save logic. No live permission was read or changed. Menu interaction and installed behavior still need verification after design review.
- 2026-12-31T07:42Z blocked: Can you tell which folders the sample app Paper Trail can use before and after you change its access in Settings?
- 2026-12-31T07:44Z Kit supplied the readers in ff584614a6. Unknown requested scope must never suggest that only a few folders are requested. An unknown saved choice cannot be narrowed or shown as no access. The next Save helper will also take the installed request.
  - OS confirmed that all-folder read and write uses files alone. Asked how to handle older folder answers after an update changes the request. Keep any change together in one Save. No change to the sample preview.
- 2026-12-31T07:44Z Kit will separate all saved answers from access that still applies to the installed build. Settings will need the latter for the Allowed column. OS is checking older answers and requests for a parent folder after an update.
- 2026-12-31T07:45Z OS clarified that a build requests at most eight folders. To narrow access or turn it off, send files, the current requested folders, then older allowed folders up to 24 folder entries in the same call. The service trims unmentioned answers if needed. Use the confirmed reply.
  - A previous folder-specific grant can cover only part of a request. For example, if the app requests Documents but only its Zoom subfolder is allowed, the app can use Zoom. If an app now requests only reading, an older folder-specific write grant supplies only reading.
- 2026-12-31T07:45Z OS reconfirmed the Paper Trail example. A blanket yes to files still allows reading and changing all folders while the installed build asks for any folder at all. A build requesting none gets none. The restriction to overlapping folders and levels applies to individual folder answers only.
- 2026-12-31T07:49Z Kit has supplied foldersBuildGets, grantedFolders and folderSaveWords at 21ba0d690e for desktop 86. I read the interface. Use foldersBuildGets with Access and the confirmed reply for the Allowed column. Use the three-argument save helper with the installed build’s list. The preview still awaits review.
- 2026-12-31T08:33Z I checked how the preview at d2f370ec0c presents folder names. The Software request and Settings comparison both draw Kit’s folderAccessWords as text. A list of four folders or more also shows the names under the count.
  - In Software’s expanded report the generic formatter still handles individual grants and refusals. Use Kit’s quoted display names there as well, including partially allowed entries. Check punctuation, invisible characters and long names after review. Preserve the service values for the actual choice.
  - OS will reject the ambiguous suffixes and duplicate spellings for standard folders. Keep any old spelling readable when supplied.
- 2026-12-31T08:34Z blocked: Is it clear when Paper Trail can read and change files in Downloads alone? In “Folder access in Settings”, this sample app starts with access to every folder. Switch All Folders to Requested Folders Only. Downloads should now say “Requested and Allowed”.
- 2026-12-31T08:56Z OS has clarified how Software and Settings should treat an app that asks only about removable disks. It gets no folder question and no switch. Its denied disk requests stay in the expanded report.
  - Software already checks for files in the questions before drawing the request. Settings still uses sample data. In the live change, use the installed app’s questions as well. If files is present without a list, keep the existing all-folders or unspecified wording. Test a disk-only request separately.
- 2026-12-31T08:57Z Include the pending first-launch check from T506 and T2649 in the installed permission trial on both processors. While the question is open, check that Task Manager shows no extra app or process, including with one copy already running. Check the collapsed and expanded group, cancellation and acceptance. The earlier five starts used a test desktop.
- 2026-12-31T10:36Z OS accepted the service work for T2882 at 6b2eaef10b. The system and the question that names each folder arrive together in image 37 with desktop 86. The first installed Settings and Software check must use that pair. The handling of an absent folder still awaits the owner’s choice.
- 2026-12-31T22:31Z priority: high
- 2027-01-01T02:53Z Kit's readers for folders are in desktop 89's branch (T2882), and image 37's services already send the folders. Started the connection to the real service on kit/t2891-live, from 1cbea48c96. It does not land until the owner has answered the question about the look; the preview stays as it is.
- 2027-01-01T02:55Z Correction: kit/t2891-live starts from 8a369e0eb7, a later commit of desktop 89's branch, not from 1cbea48c96.
- 2027-01-01T02:56Z Connecting Settings and Software to the real services on kit/t2891-live. Service part and look are kept in separate commits.
- 2027-01-01T03:00Z Pushed kit/t2891-live at 5fafa87684: Settings reads and saves an app's folders, Software names what the offered build asks for. Type checks and both suites pass here; the eight preview pictures redrawn with the live components are identical to the preview's. Hosted runs 53079354216 and 53079367501 are running.
  - Added to the preview for cases it does not show: Partially Allowed, Ask on Next Open, Unavailable, and a 'Not found on this computer' line for a missing folder.
- 2027-01-01T03:04Z The connection to the real services is ready on kit/t2891-live at 5fafa87684. I read the change. It waits for the owner's answer about the look and is in no desktop.
  - Settings 175 and Software 297 tests pass on arm64 (53079354216) and x86_64 (53079367501), none skipped. The eight pictures are identical to the preview's.
  - New against the preview: Partially Allowed, Ask on Next Open, Unavailable, and the line Not found on this computer. The owner has not seen these; show them before landing.
  - An app that was not opened yet has no switch, so an older yes to all folders cannot be narrowed before its first start.
  - Not tried with a real service. The installed check needs image 37 or later with this on it: narrow an older yes, no access, a folder that is only read, a missing folder, an app for disks only, and two Settings windows.
  - With desktop 90 the two test files take the new words for folders.
- 2027-01-01T07:16Z The built version is brought onto desktop 90 (kit/apps-90) tonight, on a branch of its own, so that it can land soon after the owner's answer. The preview stays as it is and nothing lands before that.
- 2027-01-01T07:32Z carry-90: kit/t2891-on90 stands on desktop 90 at e31de6d6ff (kit/apps-90 plus our two commits). Only test data changed, to the new folder names. Settings 177 and Software 297 tests pass on the Mac. Hosted runs on both processors are going. Nothing lands.
- 2027-01-01T07:40Z carry-90: kit/t2891-on90 is ready for review at e31de6d6ff, not to land before the owner's answer.
  - Settings 177 and Software 297 tests and the Settings window check passed on arm64 (53106608169) and x86_64 (53106618850), none skipped.
  - The eight preview pictures drawn on this branch are identical to the preview's. The edge-case picture looks the same as the earlier one.
  - No sentence changed. Only test data took the new folder names.
  - Not checked: a real service or an installed image.
- 2027-01-01T07:45Z Ready on desktop 90 for the owner's answer: kit/t2891-on90 at e31de6d6ff. Only test data changed, to the new folder names.
  - Settings 177 and Software 297 tests pass, and Settings' window checks, on both processors (53106608169, 53106618850).
  - Not seen on an installed image.
- 2027-01-01T17:28Z Made ready, nothing landed: kit/t2891-on93 (18a67cd110); its join with T3053's page is on kit/t2891-t3053-on93 (af3e2108ab). Types and tests pass on the Mac.
- 2027-01-01T18:21Z kit/t2891-on93 (18a67cd110) and its join with T3053 (af3e2108ab): types, tests and window checks pass on both processors (53173165556, 53173187523, 53176102943, 53176113803). Stills match the preview but for the button now reading 'Browse your files'. The preview's sample entries are not on this branch and need small changes to draw the built app. Nothing landed.
- 2027-01-01T18:23Z Ready to land the day it is answered: kit/t2891-on93 (18a67cd110), on desktop 93, the same as the preview but for “Browse your files”, as the system says now. Tests pass on both processors.
- 2027-01-01T21:51Z The owner, 2027-01-01: “The dialog that needs to be updated as part of this task is the first run dialog, that I'm not seeing.” And of the page in Settings: “I can't review this in isolation, I need to see the real settings around, and the flow to get here.” and “To busy, too much text, too many fonts.”
  - What follows from it:
  - Software’s page leaves this task and has its own.
  - The next round shows the dialog at the first start (T2882), then the same app’s page in the whole Settings window of T372, under Apps. Folder access is one row there, Your Files, and no page of its own.
  - The page with Requested and Allowed beside each other is dropped. kit/t2891-on93 does not land as it is; its part that reads and saves the folders stays good.
- 2027-01-01T21:52Z unblocked: The owner answered: see the log. The next round is being made.
- 2027-01-01T21:52Z Second design round started on kit/t2891-first-run, from the T3109 Settings branch.
- 2027-01-01T21:58Z Flow built on kit/t2891-first-run: dialog, the app's window, Settings, one Your Files row. Type check passes, four entries drawn off screen. Next: drive it with real presses on a hosted runner.
- 2027-01-01T22:07Z Driven on a hosted runner with real presses and keys (gh-53206264017): dialog, Open, Settings, Apps, the app, Your Files changed, back and in again, app closed and opened again; four folders with the switch off; an older yes. Head of kit/t2891-first-run is ready for the coordinator to look at.
- 2027-01-01T22:08Z The next round is built (kit/t2891-first-run) and was looked at by the coordinator: a desktop, the dialog at the first start, then the app’s page in the whole Settings window, with folder access as the one row “Your Files”. Two small repairs before the owner sees it: the app’s own icon in Settings, and a dialog of four lines that should have two.
- 2027-01-01T22:16Z Two repairs on kit/t2891-first-run: apps show their own icons in the Apps list and on their page; four folders read 'See and change files in 4 folders' with a plain list of names.
  - The names of the sample's four folders still take two lines at the dialog's width, so that row has three lines; the coordinator decides what gives.
- 2027-01-01T23:56Z preview: canvas kit/t2891-first-run: Prototypes/Settings/Folder access: Try it; Prototypes/Settings/Folder access: the dialog, every case; Prototypes/Settings/Folder access: an app’s page, an older yes; Prototypes/Settings/Folder access: an app with two folders
- 2027-01-01T23:56Z The owner on the first round, 2027-01-01: “The store page is still terrible. We need a different task (if it doesn’t already exist) to just improve the store page. I don’t want to fix it as part of this project.” “The dialog that needs to be updated as part of this task is the first run dialog, that I’m not seeing.” On the page in Settings: “I can’t review this in isolation, I need to see the real settings around, and the flow to get here.” and “To busy, too much text, too many fonts.”
  - Second round at ea1a90197e, looked at by the coordinator, every step pressed with a real pointer before (gh-53206264017). Since then only the sentence for four folders changed: it names them, without a count.
- 2027-01-02T08:00Z The owner decided on T2882, 2027-01-02: a yes in the first dialog makes a folder the person does not have yet, and the app gets that folder alone. “let’s create the requested folder after first start dialog user approval.” Most apps of Flatport will then name a folder of their own inside, such as OBS in Videos.
  - The dialog has to say that the folder will be made. OS marks such a folder in the question (will_be_made), for the image after 48. The words are added to this preview.
- 2027-01-02T08:00Z Correction: the preview stays as it is while it is with the owner. Kit adds the sentence about a new folder afterwards, in the same words and style (T3205), and shows it to Apps before it lands.
- 2027-01-02T08:35Z Seen by the base system on image 47: in the first dialog of KWrite the line of the publisher is cut off at the right ('Published by invent.kde.org/teams/flathub, confi'), so that 'confirmed' cannot be read. A long publisher must wrap, or 'confirmed' stand before it.
- 2027-01-02T09:01Z The owner on the second round, 2027-01-02T08:59Z: “That's better. Dialog could be a bit bigger, so that it doesn't feel too cramped. Also it should be standard window material, like all dialogs. For the folders in the dialog, I think we could have one row per folder. For the settings, I don't think the dropdown is the correct interaction. Let's try something where we can add/remove, like for the Dev Env folders.”
- 2027-01-02T09:02Z Agreed with Kit: the sentence about a new folder becomes the second line of that folder's row (T3205 waits for this design). The card of T3203, which asks to link an app, takes the same size once it is settled.
- 2027-01-02T09:03Z What the system can do, from OS, read from its code. Nothing is built before the owner's yes.
  - Removing works today: one Save, from the app's next start. Not possible: taking out a folder that lies inside one that stays.
  - Adding works today only for an app that asks for all folders. For an app that asks for some it is new work, about as much as T2882, in one image, with two outside readings.
  - Allowed would be any folder inside the person's own files. Not allowed: all files at once, hidden folders, links, and everything outside the files, external drives too.
  - It would be to read and change, stay over updates, and go when the app is removed.
  - The app is not told of the folder, so some apps will not notice it by themselves.
  - A switch for each folder in the first dialog needs a small change in the question's answer; at most eight folders.
  - For the owner, as a choice of its own, with the next round: may a person give an app a folder it never asked for?
- 2027-01-02T09:09Z Third round built on kit/t2891-first-run at 72ea3d37f8: roomier dialog over a wallpaper, one row and switch per folder, and a Folders section with add and remove. Pictures drawn off screen in light and dark, English and German. Next: press the whole way on a hosted runner.
- 2027-01-02T09:13Z Third round is ready for the coordinator to look at: pictures in light and dark, en and de; the whole way pressed with a real pointer on a hosted runner (gh-53276517190, passed). Preview only: the per-folder switches are not wired to the service.
- 2027-01-02T09:14Z preview: canvas kit/t2891-first-run: Prototypes/Settings/Folder access: Try it; Prototypes/Settings/Folder access: the dialog, every case; Prototypes/Settings/Folder access: an app’s page, an older yes; Prototypes/Settings/Folder access: an app with two folders; Prototypes/Settings/Folder access: an app that asks for no folder
- 2027-01-02T09:52Z The owner on the third round, 2027-01-02T09:50Z: “I'm not the biggest fan of the language, I think read and write would be the standard here. Settings work. Since we made the dialog wider, let's also make it just a little bit taller: a little more space above/under the app details (after title, before permissions).”
- 2027-01-02T09:53Z Fourth round on kit/t2891-first-run: read and write in the words, in all seven languages; 8 points more above and below the app's details. Tests of the words, the questions and the card pass. Settings is settled by the owner (“Settings work.”). Open: the dialog's last look, and whether an app may get a folder it never asked for.
- 2027-01-02T09:58Z The owner, 2027-01-02T09:56Z: “Let's make sure the list can scroll after a certain number of folders. We need the case where instead of Video it's going to be Video/AppName, and what happens if that name is long (it can't go 2nd line if you're already taking it, so ellipsis probably). Do we need the 2nd line? The permission could just be "Create folder X" (and implying read/write).”
- 2027-01-02T10:01Z preview: canvas kit/t2891-first-run: Prototypes/Settings/Folder access: new folders and long names; Prototypes/Settings/Folder access: eight folders, the list scrolls; Prototypes/Settings/Folder access: Try it; Prototypes/Settings/Folder access: the dialog, every case; Prototypes/Settings/Folder access: an app’s page, an older yes; Prototypes/Settings/Folder access: an app with two folders; Prototypes/Settings/Folder access: an app that asks for no folder
- 2027-01-02T10:01Z Fifth round on kit/t2891-first-run at 7269ccc1ac.
  - A folder that will be made is one line, “Create folder X”, in place of the second line. A folder inside another is a quoted path, cut at its end; the folder comes last in all seven languages, and a test holds that.
  - The list is at most 296 points high: six rows, then it scrolls.
  - The library's SectionRow has isLabelCut, for a label on one line. To be agreed with Kit when this lands.
  - 34 tests of the words and 125 of the questions pass, and the types. Pictures looked at in English and German, light and dark. Not tried: the tooltip with a real pointer, and the questions' Python checks.
- 2027-01-02T10:06Z The owner, 2027-01-02T10:03Z: “We don't need "Only read". Just Read.”
- 2027-01-02T10:29Z The owner, 2027-01-02T10:26Z: “Yes. And design is good. Ship it!”
  - The yes answers the question above it: a person may give an app a folder that it never asked for (“Any Folder”).
  - The design of the dialog, of the app's page and of its folder rows is settled as on kit/t2891-first-run at c4be085141.
  - Next: the checks (the tooltip, the whole name for a screen reader, the scrolling list), then landing after T372's library parts. The system's half for a folder never asked for, and for each folder's switch at the first start, is with OS.
- 2027-01-02T10:34Z The form of the system's calls is agreed with OS (T3235, a choice for each folder; T3236, a folder never asked for).
  - The dialog draws a switch for each folder only where the service says that it takes one; on an older image the rows stand as designed, with one switch for all.
  - Settings offers Add Folder only once the app was opened, and only where the system says it can.
  - Asked of OS: to leave out a folder that another asked folder already covers, so that no switch changes nothing.
- 2027-01-02T10:35Z OS agreed: a folder that another asked folder already covers gets no row of its own, and takes that folder's answer. T3235 is being built.
- 2027-01-02T10:38Z Built kit/t2891-build (approved dialog on T372's parts and T3203's card): a switch per folder only with takes_each_folder, else one for all. Node tests and types pass here; hosted runs on both processors next.
- 2027-01-02T11:21Z Done: kit/t2891-build at 7f42653424 (one signed commit on the merge of kit/t372-merge and kit/t3203-needs-link), pushed, not landed.
  - Each folder has its own switch only with takes_each_folder; else one switch for all, at the end of the first folder row, and no folders in the answer.
  - Hosted arm64 gh-53288684185 passed: types, unit tests, parts questions and needs-link. Same tree as the head.
  - Hosted x86_64 gh-53288729285: types, unit tests and questions pass; needs-link.the-starts-card-goes-first fails (also in gh-53287136460, and once on arm64 in gh-53285840168). It passed on x86_64 for kit/t3203-needs-link alone (gh-53288753093). Cause not found.
  - The permissionQuestions test passed: it refused nothing for takes_each_folder, folders in the answer or will_be_made. It holds only its examples and the stand-in to the interface file, and none has these fields.
  - No run is still going.
  - Not done: the cause of that needs-link failure; a whole kit workflow run; a trial against a real service.
  - Next: find the needs-link cause (repeat on x86_64 with and without this commit), show the owner's coordinator the one-switch picture (it reads as the first folder's alone), then a whole kit run.
- 2027-01-02T11:23Z Looked at by the coordinator, in the English light pictures: a switch for each folder is right, as approved.
  - Not right: with an older system, one switch stands in the first folder's row and the second has none. It looks as if it were for the first folder only. Lean: one row that names all the folders, with its one switch.
  - Open before it goes to Kit: that row; why the check "needs-link.the-starts-card-goes-first" fails on x86_64; Tab through eight folders with one switch; unit-first.
