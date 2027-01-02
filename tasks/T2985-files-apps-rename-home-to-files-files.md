---
id: T2985
title: Files & Apps — Rename Home to Files (~/files), add Go > Home (~/) read-only root, and use ~/trash
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T11:18Z
parent: T2983
preview: canvas kit/t2985-places: Apps/Files/Places/Folder signs; Apps/Files/Places/Home and Apps; Apps/Files/Places/Apps
priority: high
---

## Goal

Update Files and first-party apps for the unified account hierarchy decided by the owner on 2026-12-31 (paired with OS T2983 and Kit T2984).

Owner, 2026-12-31:

"And let's call it files. Both the folder and in the UI. This way you have Apps and Files. Which makes sense. And Home is in the go menu, it's one level up and is the root of what the user can see. That also can't write anything in home, nor delete/rename anything."

Requirements:
- Rename the personal-files folder and sidebar item from "Home" (~/user) to "Files" (~/files) — sitting cleanly beside "Apps" (~/apps) in the sidebar.
- Add a non-removable "Home" item in Files' top Go menu (not a sidebar favorite) that navigates one level up to ~/ showing apps, config, files, and trash.
- Enforce/reflect that Home (~/) is read-only: users cannot create folders, drop/paste files, rename, or delete top-level entries inside ~/.
- Point Files' Trash operations and Trash view to ~/trash (matching OS T2983 and Kit T2984, replacing /home/.volume/<uid>/trash).
- Update Settings, Software, and Open/Save chooser wording where "Home" meant ~/user to "Files" (~/files).

## Choice

In Files, should people be able to change things inside Apps and Config, or only look?

Apps holds each app's own data, and Config the settings of programs. Deleting something there can break an app or lose what it saved. Home itself never changes, as you said.

In Open Preview, press Go, then Home, and open Apps or Config. You can also say there if the names and the Go menu are right.

1. Only look: changes are made in the apps and in Settings
2. Change them like any other folder

Lean: 1

## Answer

- 2027-01-01T21:32Z wrote: I need to see the preview first.

## Thread

- 2027-01-01T03:00Z agent, iteration 1: Home is one level up from Files, in a new Go menu. Look, but nothing there can be changed.
  - In the preview, press Go in the bar above the window, then Home. Or open Files and press Enclosing Folder.
  - Home shows four folders: Apps, Config, Files and Trash. Trash opens the view you know, with Put Back.
  - Apps is also in the sidebar. Apps and Config only open for looking; the switch appsAndConfigReadOnly shows them the other way.
  - The files are samples. The list inside Apps is plain for now; its own design is T771.
- 2027-01-01T21:32Z owner: Could not open preview.
- 2027-01-01T21:34Z agent, state: You’re right, it failed. The cause is found: your press was taken for an agent’s, and agents may not open windows here. The repair is being put in place now. I’ll write here when you can press Open Preview again.
- 2027-01-01T21:34Z agent, iteration 2: Open Preview works again, please press it once more. It was our fault: your press was taken for an agent’s, and agents may not open windows on your Mac.
  - Is Home one level up from Files right like this, and may people change things inside Apps and Config?
  - In the preview, press Go in the bar above the window, then Home. It shows Apps, Config, Files and Trash, and nothing at that level can be changed, as you said.
  - Open Apps or Config. There you can only look. The switch appsAndConfigReadOnly in the canvas’s controls shows them as folders like any other.
  - I’d keep them for looking only: deleting something there can break an app or lose what it saved. Changes are made in the apps and in Settings.
  - The files are samples. How the list inside Apps looks is a design of its own (T771).
- 2027-01-02T07:47Z owner: Do you think apps/config/files should be uppercase? Or is that only in the Files app?
  - Yes Home one level up is good.
  - The Files dir also needs a special icon, it can't just be the plain folder. Same for Apps and Config. Trash will naturally get the trash icon.
  - Apps should also list the actual app name + icon and present special actions, but we've prototyped that already.
- 2027-01-02T07:49Z agent, state: Thank you, working on all three. Your question first: no, I would keep them lower case on the disk, and upper case only in the Files app.
  - On the disk they are apps, config, files and trash: that is what you type and read in Terminal, and lower case is easier there.
  - In Files they are shown as Apps, Config, Files and Trash, like every other name of a place. The preview does this already.
  - Home stays one level up, as it is.
  - Next in the preview: icons of their own for Files, Apps and Config, the trash icon for Trash, and inside Apps the real apps with their names, icons and actions, taken from the prototype you have seen. I write here when it is on screen.
- 2027-01-02T08:03Z agent, iteration 3: Files, Apps and Config have icons of their own, Trash has the trash icon, and Apps lists the real apps.
  - In the preview, press Go, then Home. Files has a sheet of paper on its folder, Apps four tiles, Config two sliders. They are pressed in, like the signs you approved for Documents and Downloads, which Files now shows as well.
  - Trash is the frosted one you chose for the dock. The little more width you asked for there comes here too.
  - Open Apps: names and icons as they are, the uninstalled ones pale at the end. Press an app with the right button for its actions: Open, Show App Data, Move to Trash.
  - Folder signs, the last entry, shows all signs side by side, small and large.
  - The apps are samples, and nothing is removed. The headings Installed and Uninstalled from the earlier preview are not in this one yet: the list of today cannot draw them, they come with T1960.
  - Are the three signs right? And one question is still open: inside Apps and Config, only look, or change things like in any folder? I would keep them for looking only. The switch appsAndConfigReadOnly shows both.
- 2027-01-02T09:53Z owner: For the casing: Documents/Downloads are actually uppercase though right?
  - And the preview is broken.
- 2027-01-02T09:55Z agent, state: I’m looking at why the preview is broken, and checking the folder names on the disk. I’ll write here with both.
- 2027-01-02T09:57Z agent, iteration 4: The preview was empty, and that was my mistake: I had given it a wrong name to open. It is repaired, please press Open Preview again.
  - It has three pages: Home and Apps, Apps, and Folder signs.
  - You’re right about the casing: on the disk, Documents, Downloads and Projects are uppercase. Only the four above them are lower case: apps, config, files and trash. My last answer left that out.
  - I would keep it so. The four are fixed places of the system, which you meet by name only in Terminal. What is inside files is yours, and is named as you read it. In the Files app all of them are uppercase.
  - Making the four uppercase too is possible, but it changes the home folder of every account and every path the system uses.
  - Still open from before: are the three signs right, and is it only looking inside Apps and Config? I would say only looking.
- 2027-01-02T10:06Z owner: What's the difference between locations and favorites? I guess locations can't be changed? Then I would have Apps as first item in locations.
  - Almost everything is good. Last problem: the sidebar icon for "Files". What other options do we have?
- 2027-01-02T10:08Z agent, state: You guessed right: locations can’t be changed, favorites are yours. Apps moves to the top of Locations. I’m drawing several icons for Files in the sidebar, side by side.
- 2027-01-02T10:11Z agent, iteration 5: Which icon should Files have? The first page of the preview shows eight, each in the whole sidebar.
  - I would take 3, Two folders: Files is the folder that holds the others. The plain folder of today looks almost like Projects.
  - 5 and 6, the sheets, fit the name but sit right above Documents, which is a sheet too. 2, 4, 7 and 8 are there to compare.
  - In “Home and Apps” the switch filesIcon puts each one in the real window.
  - Apps is the first item in Locations now, above Trash.
  - The difference: Locations are fixed places of the computer. Favorites are shortcuts that you choose. Adding, removing and reordering them is designed (T1690) but not in the app yet, so today both lists are fixed.
  - Still open: inside Apps and Config, only look? I would say yes, and take it so if you don’t object.
- 2027-01-02T10:17Z owner: Folder with person is good. That way we can match that in the yellow folder.
- 2027-01-02T10:18Z agent, state: Folder with person it is. I’m drawing the same person on the yellow folder now.
- 2027-01-02T10:23Z agent, iteration 6: The Files folder now has the same person, on the yellow folder and in the sidebar. Is the design right, so that I can build it?
  - On the yellow folder the head is filled, like the tiles and knobs on Apps and Config. With an outline it looked like a keyhole.
  - I would build it as shown: Home one level up, Apps first in Locations, and Apps and Config for looking only.
- 2027-01-02T10:28Z owner: Right idea, but it looks like an unhappy face. Let's try another version.
  - Also, I'm not sure the inverted versions of the icons work. The folder in the background should be the same color, it's the document that should be dark yellow.
- 2027-01-02T10:29Z agent, state: You’re right about the face; I’m drawing other people for it. And for a selected row: front and back of the folder in the same color, and the document in dark yellow.
- 2027-01-02T10:30Z agent, iteration 7: Both are redrawn, on the first page of the preview. Is it right now?
  - The person is a whole figure, with filled shoulders in place of the arc that looked like a mouth.
  - On a selected row the folder is light, front and back, and the document in it is dark yellow. This goes for every folder icon, not only these.
- 2027-01-02T10:41Z owner: That's all much better.
  - One last test: don't make the paper in the folder dark yellow on select, let's try another non-white color that it less contrasted with the white.
- 2027-01-02T10:43Z agent, state: Trying softer colors for the paper, side by side.
- 2027-01-02T10:43Z agent, iteration 8: The paper in a selected folder is now a soft gold, close to the white. It follows your accent color, so it is a soft blue on blue. I compared four tones on four accents, and this one was the calmest that still reads as paper.
  - If it’s right, I build everything as shown: the places, the signs and the icons.
- 2027-01-02T10:52Z owner: Ok that's good. Ship it.
- 2027-01-02T10:54Z agent, state: On it: building the places, the signs and the icons as shown.

## Done when

- [ ] Rename ~/user (Home) to ~/files (Files) across Files sidebar, Open/Save dialogs, Settings, and Software
- [ ] Add non-removable Go > Home (~/) in Files showing read-only root (apps, config, files, trash) with create/write/rename/delete disabled
- [ ] Point Files Trash to ~/trash in sync with OS (T2983) and Kit (T2984) and verify on both architectures

## Log

- 2027-01-01T02:25Z started
- 2027-01-01T02:25Z First reading of desktop 88 and the Trash view branch.
  - Few places hold the path: Files starts in ~/user, Settings finds the projects folder there, and Files reaches the Trash through /home/.volume. Files already expects files and trash side by side on one volume, so the new places suit it.
  - Work in two parts. First the names and paths: the sidebar, dialogs, Settings and Software say Files for ~/files. Then Home in the Go menu, which is new: Files has no Go menu today, and the root of its windows is the personal folder.
  - Nothing of this lands before the matching OS image. The Trash view itself still waits for the owner’s answer in T2885.
  - Asked OS and Kit: one mount for files and trash, what a person may change inside apps and config, and whether dialogs offer Home.
- 2027-01-01T02:25Z Agreed with Kit: the three parts land together in desktop 90 and its image, not in 88 or 89. Dialogs give apps only what is inside ~/files, never Home, config, apps or trash. Every program uses the same path.
  - The names and paths are in work on kit/t2985-files.
  - A machine that takes that image without a reset would show an empty Files, with its files still in ~/user. The reset comes first, by the owner’s word.
- 2027-01-01T02:26Z Agreed with Kit how the Trash opens: it is an ordinary place now, so the dock, Home and Show in Files all ask for the path ~/trash, and Files shows its Trash view for it. Files never shows the two folders inside as folders.
  - The Trash view on kit/t2885-view keeps its place with a marker of its own in the saved window. With the new layout the path replaces that marker.
  - The portal refuses Home, config, apps and trash by the folder really opened, so a link does not get round it. Kit tests each.
- 2027-01-01T02:27Z OS settled the layout and tried it. Everything stands under the account folder on one mount, and a move from files to trash and back is one rename. Nobody can change the top level. The system makes a missing Trash at a sign-in; no app does.
  - An account of the old form is left untouched, and the sign-in says so. So nothing looks empty after an update. This corrects the entry above.
  - Our part is brought onto desktop 89 and goes to OS, who makes the joint branch for desktop 90.
  - Open: whether Files lets a person change things inside apps and config, or only look. The system allows it. This is a question for the owner, with the design of Home.
- 2027-01-01T02:30Z Names and paths done on kit/t2985-files: files and trash under the account folder, the person's folder called Files, a folder icon. Local suites and types pass. Window checks running on both processors, with a job-only stand-in for Kit's half.
- 2027-01-01T02:48Z Step 1 is on kit/t2985-files at 83e51eeeca. Hosted runs gh-53077309730 (x86_64) and gh-53077315594 (arm64) passed with a job-only stand-in for Kit's half: types, the Files, Settings and Software suites, and Files' window checks in a locked account folder, where Move to Trash and Undo kept the same file.
  - Not to land before the OS image and Kit's half. Without Kit, the window checks that go through Kit's own folder name were not run.
- 2027-01-01T02:50Z Step 1 head is now 98ccff4571: only comments changed since the hosted runs. Off-screen pictures of Files, Open and both Save dialogs looked at in light and dark. Step 2 not started.
- 2027-01-01T02:50Z Step 1 is ready on kit/t2985-files at 98ccff4571: paths from one place, and Files where the apps said Home. I read the change and both runs, and looked at the window.
  - 209 window checks and all tests of Files, Settings and Software pass on x86_64 (53077309730) and arm64 (53077315594); one test is skipped. Trash and Undo are one rename each in an account folder with a locked top.
  - The sidebar shows a folder in place of the house. German and Korean are drafts.
  - Not tried with the parts of OS and Kit, or on an image.
  - Step 2: a saved window names a place beside its path, so Files keeps its paths. The design of Home goes to the owner first.
- 2027-01-01T02:53Z Home preview: started on kit/t2985-home. It joins the Trash view branch 05480bd23f so the preview shows the real Trash view. Design preview over sample data only.
- 2027-01-01T02:55Z OS settled the words of folder permissions for desktop and image 90: ~/user/NAME becomes ~/files/NAME, and user in a list of folders becomes files. The old words are not read any more. Kit's library carries the change; our apps pass the words on unchanged (T2891).
- 2027-01-01T02:59Z preview: canvas kit/t2985-home: Apps/Files/Home and Go menu
- 2027-01-01T02:59Z Home preview pushed on kit/t2985-home at 6f017b9997 and registered: entry "Apps/Files/Home and Go menu". Types, translation check, Files node tests (888 pass, 103 skipped, 0 fail) and canvas package tests pass; 14 state stills looked at in light and dark. Not tried in a live window; full workflow run not started. Not for landing: it includes the Trash view, which is not yet approved.
- 2027-01-01T03:00Z asked: In Files, should people be able to change things inside Apps and Config, or only look? Apps holds each app's own data, and Config the settings of programs. Deleting something there can break an app or lose what it saved. Home itself never changes, as you said. In Open Preview, press Go, then Home, and open Apps or Config. You can also say there if the names and the Go menu are right. (1: Only look: changes are made in the apps and in Settings; 2: Change them like any other folder)
- 2027-01-01T03:00Z Iteration 1 of Home and the Go menu is with the owner (kit/t2985-home at 6f017b9997). I looked at Files, Home with the menu open, Columns, Apps and Trash.
  - The branch holds the Trash view, so it does not land as it is.
  - Not tried in a live window: double-click, Back and Forward, and the keys.
  - The question is whether Files may change things inside Apps and Config; I lean to looking only.
- 2027-01-01T03:40Z OS settled the layout's behavior (T2983): one writable mount, with Home and trash locked by the immutable attribute. A change there is refused as not permitted, no longer as read-only. Files to Trash and back is one rename; between files and apps or config it is a copy.
  - Files already took both answers in two places. The third, which tells whether a file can be saved, takes it since 469f81f075 on kit/t2985-files. Types pass; a test would need administrator rights, so check it on the installed image.
- 2027-01-01T04:44Z Step 1 is green on desktop 89, kit/t2985-on89 at 2d10419b16. I read both runs: x86_64 53088418277 and arm64 53088427128.
  - Each has 209 window checks passed and none failed. Files 961 tests passed and 1 skipped, Settings 159, Software 294.
  - They ran with a stand-in for Kit's half of the folder change. The real halves meet on the joint branch for desktop 90, and it must be checked there again.
  - Step 2, Home in the Go menu, waits for the owner's answer.
- 2027-01-01T05:53Z Our half now stands on Kit's real half: kit/apps-90 at 19f24fd003, from kit/joint-90k (33869c726e), with Preview's product code (T103) too. The stand-in is gone.
  - Files takes the folder's name from Kit now. One test of Files still made an account with the old folder; it makes one as it is now.
  - On the Mac the types and tests of Files, Settings, Software, Terminal, Notes, Preview and Setup pass.
  - Window checks with Kit's real half: 53097100183 (x86_64) and 53097109977 (arm64), going.
- 2027-01-01T05:58Z Spec 16 now says it: the person's own folder is Files, and Home is one level up. It is on kit/apps-90 at 3e0521e72b, text only on top of 19f24fd003. Home in the Go menu stands there as in review, and changes inside Apps and Config as open, both for the owner.
- 2027-01-01T06:06Z The first runs with Kit's real half are red in one check, on both processors: 53097100183 and 53097109977. The refusal of a folder outside works. Our check still expected the old sentence, “only what is in Home”. Kit's says Files now.
  - All tests of the seven apps pass there. The script stopped at that check, so the ten checks of restoring windows after it did not run.
  - Repaired in the check alone, kit/apps-90 at 0b44733022. Both run again: 53098387879 (x86_64) and 53098397256 (arm64).
- 2027-01-01T06:07Z Kit's repair of the same old sentence (9823dbb1e5) is merged: kit/apps-90 at 405f57ecd9 is the head for the joint branch of desktop 90. Against 0b44733022, which is being checked, it changes one check and comments of Kit only.
- 2027-01-01T06:18Z Step 1 is green with Kit's real half, on both processors: 53098387879 (x86_64) and 53098397256 (arm64), at 0b44733022. 209 window checks each, none failed, the ten of restoring windows included. All tests of the seven apps pass.
  - The head for desktop 90 is kit/apps-90 at 7c06c93ecd. Since those runs it has one check and comments of Kit, and Setup's keyboard (T2999), which has its own green runs.
  - Left for step 1: an installed image with the real account service.
- 2027-01-01T08:06Z kit/apps-90 at 0936f92142 is green on our side on both processors: the tests of all seven apps and 209 window checks each (53109326370, 53109336364). Kit’s whole runs of the same head are going.
- 2027-01-01T08:44Z OS has read its first trial image with one Home and desktop 90 to the end. Eleven tests were red, each because of the test itself: old folder names, an order, a changed sentence. No fault of the image. The next trial has kit/apps-90 at 0936f92142 and starts when most of image 39's tests are through.
- 2027-01-01T09:31Z Desktop 90 is judged by Kit: both whole runs are green on both processors and on macOS. The head for OS's next trial with one Home is kit/joint-90 at 72fe67ec1c: this work, Settings' Back (T3013) and repairs of checks. Kit lands it on main once image 39 is there and that trial is read.
- 2027-01-01T11:12Z OS has read the second trial of one Home with desktop 90: no fault of the image. One group of tests runs again after a repair of the test. Kit lands desktop 90, and image 40 follows.
  - On image 40 an account made before is refused and has to be made anew. So the Air and the test PC get it only after the owner’s yes.
- 2027-01-01T11:12Z Correction to the entry before: image 40 does not wait for the owner’s yes on the Air. The owner, 2027-01-01, through the lead coordinator: “There's no hold, I said multiple times that [the M1 Air] is fair game. That's the whole point of this machine. This cannot be a bottleneck.” The files of the old account are backed up first.
- 2027-01-01T11:15Z Desktop 90 is on main (411d25c039), with this task's part in it. What is left is the look on an installed image, image 40.
- 2027-01-01T11:43Z Image 40 is on main (4699e2b22a) and holds this. The check on an installed system has started, on x86_64; arm64 follows.
- 2027-01-01T12:46Z Checked on TEST image 40 (x86_64): Files opens on Files, the sidebar and the Downloads tile lead into ~/files, Open and Save start there, and Home takes nothing directly. A test app's ask for ~/trash is answered as delivered but shows nothing.
- 2027-01-01T19:30Z priority: high
- 2027-01-01T21:32Z answered: I need to see the preview first.
- 2027-01-01T21:34Z Open Preview failed for the owner, and not because of this design. Since December 31 agents may open no window on the owner’s Mac; the owner’s own press was taken for an agent’s, as their Tasks app has been open since before that rule. It hits every preview with the rule in its branch.
  - Repaired at 85199e2de9 on kit/preview-press and with Kit to land. Nothing has to be restarted.
- 2027-01-01T21:34Z The repair of Open Preview is on main (85199e2de9). The preview is asked for again, with the one question that was open: whether Apps and Config are for looking only.
- 2027-01-02T07:51Z Iteration 3 started: a new preview branch kit/t2985-places from main, with drawn signs for Files, Apps and Config, the Trash drawing, and the apps list inside Apps.
- 2027-01-02T08:02Z Iteration 3 is pushed on kit/t2985-places at 849af740c6, for the coordinator to look at.
  - Entries, group Apps/Files/Places: Home and Apps, Apps, Folder signs.
  - New signs: Files a sheet, Apps four tiles, Config two sliders. Trash uses the T2884 drawing, frosted, which the owner has not approved.
  - No group headings in Apps: main's table has none yet (T1960). Nothing posted, preview line unchanged.
  - Files tests: 2 expected failures, both list the old Go menu. Translations not extracted. No live window or pointer check.
- 2027-01-02T08:02Z kit/t2985-places is now at f8d35cb5fd: the Folder signs entry also shows the selected signs at 96.
- 2027-01-02T08:03Z preview: canvas kit/t2985-places: Apps/Files/Places
- 2027-01-02T08:03Z The third round is with the owner: kit/t2985-places at f8d35cb5fd, on today's main, over sample data. The coordinator looked at Home, Apps, the signs, the Go menu, both dialogs and the smallest window, in light or dark.
  - The owner, 2027-01-02: “Yes Home one level up is good.” That part is settled.
  - Types pass. Two tests of Files fail on this branch, because they still expect the old Go menu; they are brought up to date when it is wired.
  - For Kit to agree to after the owner's yes: three new folder signs, the Trash drawing (from T2884, with its final width), and app icons in the grid of icons.
  - Known: in the smallest window the line under the title is cut. Columns shows apps as plain folders. No real pointer was tried.
- 2027-01-02T09:55Z preview: canvas kit/t2985-places: Apps/Files/Places/Home and Apps; Apps/Files/Places/Apps; Apps/Files/Places/Folder signs
- 2027-01-02T09:57Z The owner, 2027-01-02: “For the casing: Documents/Downloads are actually uppercase though right? And the preview is broken.”
  - Broken: the preview named the group Apps/Files/Places and no entry, so the window had nothing to show. It names the three entries now; each is found and drawn off-screen. The window itself was not opened by an agent.
  - Casing: the system makes files/Documents, files/Downloads and files/Projects with capitals (os/accounts/src/folder.rs); apps, config, files and trash are lower case. Advice given: leave it.
- 2027-01-02T10:08Z The owner, 2027-01-02T10:06Z: “What's the difference between locations and favorites? I guess locations can't be changed? Then I would have Apps as first item in locations. Almost everything is good. Last problem: the sidebar icon for "Files". What other options do we have?”
  - Taken as settled by “Almost everything is good”: the signs on the folders, Home one level up, the apps inside Apps. Looking only inside Apps and Config was not answered in words.
- 2027-01-02T10:11Z preview: canvas kit/t2985-places: Apps/Files/Places/The sign of Files; Apps/Files/Places/Home and Apps; Apps/Files/Places/Apps; Apps/Files/Places/Folder signs
- 2027-01-02T10:11Z Fifth design pushed on kit/t2985-places: Apps first in Locations, eight signs for Files side by side and as a switch in the window. Types pass; Files' tests 1122 pass, the two known ones for the old Go menu fail. Pictures looked at in light.
- 2027-01-02T10:18Z The owner, 2027-01-02T10:17Z: “Folder with person is good. That way we can match that in the yellow folder.”
- 2027-01-02T10:23Z preview: canvas kit/t2985-places: Apps/Files/Places/Folder signs; Apps/Files/Places/Home and Apps; Apps/Files/Places/Apps
- 2027-01-02T10:23Z Sixth design at the head of kit/t2985-places: the person is the sign of Files on the folder and in the sidebar. Types and the folder drawing's tests pass; pictures looked at in light.
- 2027-01-02T10:29Z The owner, 2027-01-02T10:28Z: “Right idea, but it looks like an unhappy face. Let's try another version. Also, I'm not sure the inverted versions of the icons work. The folder in the background should be the same color, it's the document that should be dark yellow.”
  - Read as: on a selected row the folder's front and back are both light, and the paper between them is dark yellow. Today the back is dark and the paper white.
- 2027-01-02T10:30Z Seventh design pushed on kit/t2985-places: a whole figure on Files; the selected folder's back is light and its paper dark. Types and the drawing's tests pass; pictures looked at in light.
- 2027-01-02T10:43Z The owner, 2027-01-02T10:41Z: “That's all much better. One last test: don't make the paper in the folder dark yellow on select, let's try another non-white color that it less contrasted with the white.”
- 2027-01-02T10:43Z Eighth design pushed on kit/t2985-places: the paper of a selected folder is a soft tone of the accent. Looked at on yellow, blue, red and graphite; types and the drawing's tests pass.
- 2027-01-02T10:54Z The owner, 2027-01-02 10:52Z, on iteration 8: "Ok that's good. Ship it."
  - The design is right. The build of the places, the signs, the Trash drawing and the icons starts from the design branch.
- 2027-01-02T10:56Z Build started on kit/t2985-build: the design branch with main and Open With… (T3243) merged. The one conflict in the command list keeps both.
- 2027-01-02T11:12Z Home, Apps, Config and the signs are built on kit/t2985-build. Paths inside Files are stored as before; a window outside Files saves its place beside an empty path, so an earlier Files opens it at the top of Files. Writes there are refused where they are made. Types and Files' node tests pass on the Mac. Next: tests of the refusals, window checks on both processors, pictures.
- 2027-01-02T11:16Z Pushed kit/t2985-build (e86d363b6c). The dock's Trash as it moved, and main, are merged again. Started on hosted runners: Files' window checks with a new one for Home, Apps and Config (arm64 and x86_64), and unit-first.
- 2027-01-02T11:18Z Handover. All work is committed and pushed on kit/t2985-build (e86d363b6c).
  - Done:
  - Home, Apps, Config, the Go menu, signs by place, refusal of writes where they are made, saved windows.
  - Dock Trash branch (as of c9eb8d4049) and main merged.
  - German and Korean for Home, Apps, Config. Spec, README, kit/docs/changes note.
  - Window check `check.py places`, added to the files-home part.
  - Checks:
  - On the Mac: types pass. Files node tests passed, then accountPlaces (7) and filesEditsUI (90) after their fixes; the whole suite was not rerun after the last merge.
  - Hosted, result NOT read, still running: gh-53289620842 (arm64: files-home, files-drag, show-in-files), gh-53289665718 (x86_64: files-home, show-in-files, after a build), gh-53289683406 (unit-first, arm64). The new window check has never run yet.
  - Not done:
  - Pictures: none. snapshot-mac needs --build here (no kept module); the build lock does not run on the Mac.
  - files-drag on x86_64: not run.
  - Next:
  - Read the three runs with `kit/tests/tools/remote wait ID`; fix what is red, above all the new places check.
  - Take pictures of the canvas entries Home, Apps, Config and Folder signs, light and dark, English and German.
  - Merge the dock Trash branch again if it moved.
  - T771 (kit/t771-build) also edits home.canvas.tsx and filesBrowser.tsx: whoever merges it keeps this branch's places and calls useAppsPlace(!volume && path === APPS_PATH) with isApps = !!apps.
