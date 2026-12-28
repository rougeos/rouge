---
id: T1910
title: Apps: how many would break without a Home of their own, measured
status: done
owner: t807-apps-service
area: os
created: 2026-12-27
updated: 2026-12-28T05:49Z
parent: T1071
---

## Goal

Say with numbers what each of the two ways would do to the apps people use: refusing to write in the stand-in Home, and a Home of the app's own on the disk.

The owner, 2026-12-27, answering T1082: "Let's start with the more strict approach, and we'll then do more research to evaluate how many apps actually break and whether we need to relax it to the per-app home approach. Other apps that might benefit of the per-app home are all the apps that try to write to "~/.myapp" type folders. These I would rather they write within their own per-app home than in the real user's home anyway. Can you do some research on the impact of this? That might sway me to do per-app home from the start."

Two halves:
- What the apps say of themselves: the permissions of all apps in the largest catalogue.
- What they do: the most used free apps started on hosted machines, each with the Home of today, with one that refuses, and with one of the app's own.

The base makes the measurement. Apps looks at what it means for Files, for removing an app and for storage.

## Choice

Should each app get a small Home folder of its own, from the start?

You asked how many apps break when an app may not write in its stand-in Home, and what that means for the apps that write to "~/.myapp". Both are measured now.

How it works. An app in the sandbox never sees your real Home. It gets a stand-in. Today the stand-in is in memory and gone when the app closes. The strict way you chose to start with makes it refuse. The other way keeps it on the disk, in the app's own folder.

What was tried. The 150 most used free apps, each started twice with each kind of Home. 141 show a window and can be compared.

- With a Home that refuses, 5 of the 141 stop working: GIMP, Thunderbird ESR, Arduino IDE, Logseq and Faugus Launcher. A sixth, calibre, goes on only after you pick another folder.
- With a Home of their own, none stops.
- Today, 3 of them forget their settings at every close.
- 17 of the 141 make hidden folders in the Home. 115 write nothing there beyond the folders they already declare and keep.

One example. With a Home that refuses, GIMP shows "User installation failed!" and a Quit button. With a Home of its own it opens, and it remembers its settings.

What a Home of its own costs:

- A document that an app saves there is kept, but it lies in that app's folder and not in your Documents. Files shows it there, also after the app was removed.
- If you remove an app together with its data, those documents go too. The question before it has to say so.
- Very little disk: under 2 MB for 140 of the apps together, and 415 MB for Arduino IDE.

What refusing costs: about 1 app in 28 looks broken, and people would blame the system. Its good side: a document can never end up in a place where you don't look.

In both ways the app sees nothing of your real files, and "~/.myapp" never lands in your real Home.

How far to trust it: nothing was clicked or typed in the apps, so these are the least that break. 22 of the 141 stopped at a first question of their own, or at something the test machine lacks.

Also found on the way: a file downloaded with a browser from the store is lost when the browser closes. That is a fault of ours, whichever way you choose, and its repair is already in work (T1958).

Lean: a Home of its own from the start.

1. A Home of its own for every app, from the start (Recommended)
2. Keep refusing, and give a Home of its own only to the apps known to need it, from a list we keep
3. Keep refusing for every app

Lean: 1

## Answer

- 2026-12-28T05:21Z option 1: A Home of its own for every app, from the start (Recommended); I don't understand the browser issue. Why wouldn't it download to ~/Downloads?

## Thread

- 2026-12-28T05:24Z agent: Thank you. Every app gets a Home of its own, from the start. That is recorded, and the work on it begins now.
  - About the browser: you are right, and since yesterday's image it does save to ~/Downloads.
  - What went wrong: an app never sees your real Home, only a pretend one. The browser asked where Downloads is, got no answer, and made a Downloads folder inside the pretend Home. That one was in memory, so the file was gone when the browser closed.
  - What changed (T1958): an app that may use your Downloads is now told where it is. On the test PC, Chromium from the store saved a 3 MB file in your real Downloads. It was still there after the browser was closed.
  - What the new Home adds: if an app may not use your Downloads and still saves something by itself, the file is kept in that app's own folder instead of being lost.

## Done when

- [x] Counted: how many apps declare a folder of their own in the Home, or ask for the whole Home, among all and among the most used
- [x] Measured on x86_64, with the most used free apps: which start, which open a window, and which write outside their own folders, with each of the three Homes
- [x] A page of at most one screen for the owner, with the numbers, a recommendation and what each way costs

## Log

- 2026-12-27T02:08Z Counted from the permissions that the 4,224 apps on Flathub ask for:
  - Of the 100 most used, 15 declare folders of their own in the Home that must stay (`.mozilla`, `.thunderbird`, `.minecraft`, `.vscode-oss`), 18 name hidden folders of the person's Home, and 36 want to write in the whole Home. 31 ask for nothing there.
  - Of all 4,224: 352 (8 %) declare folders that must stay, 199 (5 %) name hidden folders, 976 (23 %) want the whole Home, 2,636 (62 %) ask for nothing.
  - Folders that an app declares as its own are on the disk already, with either way. What nobody knows from this: which of the others write in the Home without saying so.
- 2026-12-27T02:08Z checked: Counted: how many apps declare a folder of their own in the Home, or ask for the whole Home, among all and among the most used
- 2026-12-27T02:08Z started
- 2026-12-27T02:09Z What each way means for a person, from Apps:
  - Refusing: a save that fails must leave the work open, so that another folder can be chosen. Files never hears of it and cannot help.
  - A Home of its own: a folder apart in the app's storage. It stays when only the app is removed, and Files can show it. Removing the app with its data warns that documents may go too. Settings counts it once, as app data.
  - Its cost: large downloads and leftovers stay, and settings cannot be told from documents for certain.
- 2026-12-27T02:13Z How it is measured. The sample: the 150 most used apps that are free software and built for x86_64, which are among the 175 most used of all. One is left out because it fetches a program that is not free by itself.
  - Each app starts twice with each of three Homes: in memory as today, refusing to be written, and a folder of the app's own. The data stays between the two starts.
  - A window counts, looked at after 40 s. Then its windows are asked to close, and the app is ended if it stays.
  - A second sample stands apart: 15 apps of the 82 that Apps listed, those that ask to write in a hidden folder of the Home and declare nothing as their own (T1909). Its numbers are not mixed with the first.
  - The pilot of ten apps runs on a hosted machine: gh-52042868668.
- 2026-12-27T02:35Z The pilot of ten apps works (gh-52043210809, 15 minutes). GIMP does what it did on our image: with a Home that refuses it says "User installation failed!", with a folder of its own it keeps its settings, and today it loses them.
  - Two faults of the trial itself, found by reading it whole and repaired: an app whose starter hands over and ends was taken for ended (VSCodium), and the look into today's Home read the wrong folder. The pilot's ten are run again with the others.
  - A limit to say with the numbers: nothing is pressed in an app, so one that stops at a first question is measured only up to there (Signal).
  - The first six groups run now, on six hosted machines. The organization has 60 at once, so the 17 groups go in three waves.
- 2026-12-27T03:01Z First 60 of the 150 apps tried. Their numbers are not kept, because the trial itself was at fault for some of them.
  - Six apps found no display in any of the three Homes: the trial did not say that the session is a Wayland one. One more wanted sound and one the system bus.
  - Repaired. The 60 are run again with the rest, so that all numbers come from one method.
  - Clear so far: with a Home that refuses, GIMP and Thunderbird ESR show only an error and Logseq shows no window. All three work today and with a Home of their own.
- 2026-12-27T03:19Z The repaired trial works (gh-52047829442): eight of the ten apps tried again now open a window, among them all that had found no display.
  - Two stay out as not measurable: Zed ends by itself, and Hidamari wants the system's login service, which a hosted machine does not have.
  - Thunderbird ESR shows "Profile Missing" a second time with a Home that refuses, so it counts.
  - All 17 groups run now, six at a time.
- 2026-12-27T04:12Z All 17 groups were started before the session restarted; none is missing. Twelve have ended and their results are here (120 apps). The last five run on their hosted machines: gh-52054721251, gh-52054728481, gh-52054738846, gh-52054749487, gh-52054758646.
  - The results of the twelve are read meanwhile.
- 2026-12-27T04:30Z All 165 apps are through: 150 of the main sample, 15 of the second. Of the 150, 137 show a window today and can be measured. 13 do not, and neither do two of the second sample.
  - Those 15 get one more try, each in two ways: started without its launcher, and in an X11 session. Four jobs: gh-52056978223, gh-52056987021, gh-52056995544, gh-52057003165.
  - So far, with a Home that refuses, four of the 137 stop: GIMP, Thunderbird ESR, Arduino IDE and Faugus Launcher. With a Home of their own, none does. Logseq is a fifth, seen in the first run and tried again now.
- 2026-12-27T04:31Z A gap in the method, found while reading: the trial listed the files an app writes in a Home of its own, not the empty folders it makes there. A camera app, for example, makes a folder for its photos before the first photo.
  - All 17 groups run once more for that, only with a Home of their own, which takes about a third of the time. The numbers for the two other Homes stand.
  - All pictures of the 165 apps are looked at. Some apps stop at a first question or at something the hosted machine lacks, the same with each Home. They are counted apart, because little is measured behind that window.
- 2026-12-27T04:56Z The second chance is in. Four more of the 150 can be measured: Weather, Maps, RetroArch and Logseq. That makes 141. Nine stay out: they are background programs, or want a service that a hosted machine does not have.
  - Logseq is the fifth that stops with a Home that refuses. It shows no window, again on a repeat.
  - RetroArch crashes now and then with every Home, so that is not the Home's doing.
  - One of the second sample, X Minecraft Launcher, showed no window at some first starts, more often with a Home of its own. Its first start is repeated eight times with each Home (gh-52059563586), so that chance is told from cause.
- 2026-12-27T04:56Z The empty folders show something that the files did not: Firefox, Zen, Waterfox, LibreWolf and ONLYOFFICE each make a Downloads folder at the top of the app's Home, and Audacity makes Documents/Audacity4 for its projects.
  - Our image does not tell apps where the person's Downloads folder is, so these are their own guesses.
  - One more small test, on a hosted machine and with a test file of our own: seven browsers are opened on a download, with each of the three Homes, to see where the file is afterwards (gh-52059639406).
- 2026-12-27T04:58Z Downloads are counted apart, on the coordinator's word: that apps are not told where the person's Downloads folder is, is a fault of today's image whatever Home an app gets, and it is being repaired (T1958). It is no argument for one of the three Homes.
  - The seven browsers are opened on the same download once more with the folder named to them, to see whether each follows it (gh-52059775024).
- 2026-12-27T05:14Z Downloads with the folder named to the app (gh-52059775024), the same with each of the three Homes:
  - Firefox, Chromium and Zen saved the file in the person's Downloads at every start. Brave, LibreWolf and ungoogled-chromium open a Save dialog that proposes that folder.
  - Waterfox first asks whether to open or to save, so its folder was not seen. No browser was seen to ignore it.
  - X Minecraft Launcher: eight more rounds with each Home. Its first start shows a window in 0 of 8 rounds today, 2 of 8 with a Home that refuses, 3 of 8 with one of its own. The second start nearly always does. So that is chance, not the Home.
- 2026-12-27T05:20Z Measured. 165 apps, two starts with each of three Homes, every failure run a second time.
  - The 150 most used free apps: 141 can be measured. With a Home that refuses, five stop: GIMP, Thunderbird ESR, Arduino IDE, Logseq, Faugus Launcher. With a Home of their own, none stops.
  - Three lose their settings between two starts today: GIMP, Arduino IDE, Logseq. Nobody signed in anywhere, so nothing is known about sign-in.
  - In a Home of their own, 17 make hidden folders and 6 make visible ones. Six more make only Downloads, which is counted apart (T1958). 115 write nothing there.
  - Second sample, 15 apps that ask to write in a hidden folder of the Home: all can be measured, two stop when refused (Dungeon Crawl, Rewaita), none with a Home of its own.
  - Limits: nothing was pressed or typed, and 22 of the 141 stopped at a first question or at something the machine lacks. So these are the least that break.
  - The page for the owner and the table by app are with the coordinator.
- 2026-12-27T05:21Z checked: Measured on x86_64, with the most used free apps: which start, which open a window, and which write outside their own folders, with each of the three Homes
- 2026-12-27T05:21Z checked: A page of at most one screen for the owner, with the numbers, a recommendation and what each way costs
- 2026-12-27T05:21Z asked: Should each app get a small Home folder of its own, from the start? You asked how many apps break when an app may not write in its stand-in Home, and what that means for the apps that write to "~/.myapp". Both are measured now. How it works. An app in the sandbox never sees your real Home. It gets a stand-in. Today the stand-in is in memory and gone when the app closes. The strict way you chose to start with makes it refuse. The other way keeps it on the disk, in the app's own folder. What was tried. The 150 most used free apps, each started twice with each kind of Home. 141 show a window and can be compared. - With a Home that refuses, 5 of the 141 stop working: GIMP, Thunderbird ESR, Arduino IDE, Logseq and Faugus Launcher. A sixth, calibre, goes on only after you pick another folder. - With a Home of their own, none stops. - Today, 3 of them forget their settings at every close. - 17 of the 141 make hidden folders in the Home. 115 write nothing there beyond the folders they already declare and keep. One example. With a Home that refuses, GIMP shows "User installation failed!" and a Quit button. With a Home of its own it opens, and it remembers its settings. What a Home of its own costs: - A document that an app saves there is kept, but it lies in that app's folder and not in your Documents. Files shows it there, also after the app was removed. - If you remove an app together with its data, those documents go too. The question before it has to say so. - Very little disk: under 2 MB for 140 of the apps together, and 415 MB for Arduino IDE. What refusing costs: about 1 app in 28 looks broken, and people would blame the system. Its good side: a document can never end up in a place where you don't look. In both ways the app sees nothing of your real files, and "~/.myapp" never lands in your real Home. How far to trust it: nothing was clicked or typed in the apps, so these are the least that break. 22 of the 141 stopped at a first question of their own, or at something the test machine lacks. Also found on the way: a file downloaded with a browser from the store is lost when the browser closes. That is a fault of ours, whichever way you choose, and its repair is already in work (T1958). Lean: a Home of its own from the start. (1: A Home of its own for every app, from the start (Recommended); 2: Keep refusing, and give a Home of its own only to the apps known to need it, from a list we keep; 3: Keep refusing for every app)
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:21Z answered: option 1 (A Home of its own for every app, from the start (Recommended)); I don't understand the browser issue. Why wouldn't it download to ~/Downloads?
- 2026-12-28T05:23Z priority: cleared
- 2026-12-28T05:49Z done

## Result

The owner chose on 2026-12-28 (05:21Z): a Home of its own for every app, from the start.
It is decision D448. T2297 builds it.
