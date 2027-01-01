---
id: T3033
title: Files: its windows come back after Quit
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:01Z
parent: T2769
---

## Goal

On image 39 the windows of Files come back after sign-out, but not after Quit. Files opens with one window at Home.

They should come back with their folders, sizes and places. A window that the person closed before stays closed. This is what Files’ README says already (“Quitting or ending the session keeps the saved rows for open browsers”).

Files needs a word from Kit for it (T3032): today a Quit looks like a close of each window.

## Done when

- [x] After Quit, by every way to quit, the next opening brings back all windows that were open, and none that was closed before
- [x] Files opened by Open Folder or a document after Quit: what comes back beside it is decided and checked
- [x] Seen on an installed image, on both processors

## Log

- 2027-01-01T10:49Z started: Kit has said the form (T3032): onClose gets a reason, closed or quit. Files' half is written against it, for desktop 91. Notes and Terminal with two windows are looked at too.
- 2027-01-01T10:50Z t3033-quit: reading done on kit/t3033-quit (from desktop 90). Kit's branch kit/t3032-quit-reason is not pushed yet, so the tests give the reason through the test's stand-in window.
- 2027-01-01T10:58Z t3033-quit: Files half is pushed on kit/t3033-quit with Kit's T3032 merged. Files suite passes on the Mac; 12 new launch tests failed before the change. Cause confirmed by test: Quit closed each window by onClose and Files deleted its row. Next: window check on both processors.
- 2027-01-01T11:00Z t3033-quit: window check with a real Quit (Command-Q and the desktop's close) is in back.py; hosted jobs 53128844422 (arm64) and 53128853853 (x86_64) are running part files-home at 26d9ba1bcf. Notes and Terminal have one window each and no way to open a second, and their data is in their databases: nothing to change there.
- 2027-01-01T11:11Z t3033-quit: first real-Quit window check (arm64, 53128844422): both windows come back with folder and place, but the back one is on top. Fixing the order. x86_64 (53128853853) stopped earlier, at a Trash test of homeTrash.test.mjs.
- 2027-01-01T11:26Z t3033-quit: Files half is done on kit/t3033-quit at 3b9a11ffc4, with Kit's T3032 merged.
  - After Quit by Command-Q and by the desktop's own close, both windows come back with folder, place and order: part files-home passed on arm64 (53130243464) and x86_64 (53130252887).
  - A folder asked for, or Show in Files, opens in its own window with the kept ones beside it. Another app's file dialog opens alone.
  - Not seen: an installed image.
- 2027-01-01T11:26Z Files’ half is done and read by the coordinator (kit/t3033-quit, 3b9a11ffc4). It lands with desktop 91, as it needs T3032.
  - After Quit, the next opening brings all windows back, in their order. A window closed by the person stays closed.
  - Opened by a folder or by Show in Files, that folder is in front, and the kept windows stand behind it.
  - The order is in a small table of its own, beside the versioned ones. Accepted: an older Files passes over it and still opens everything.
  - Green on both processors with a real Quit: 53130243464 and 53130252887. Left: an installed image, with Quit from the dock and the menu bar.
- 2027-01-01T11:59Z In desktop 91, which Kit closed at 48317fb163. Its full check is running. It comes to people with image 41.
- 2027-01-01T12:18Z The full check of desktop 91 found one old test of ours, which runs on Linux only: it still wanted a new, empty window after Quit. The app is right, the test is not. Kit repairs it in 91, runs it on both processors and then lands.
  - Our own runs had taken only the part files-home. A change to how Files starts now runs the whole Files suite on Linux before it is handed over.
- 2027-01-01T12:29Z Desktop 91's whole run found a second point, in the app this time: once, on arm64, both windows came back after Quit, but the one that was behind stood in front (53135453924). Nothing is lost.
  - Likely cause, being proved: Files asks for both windows to come forward in one go, and the framework drops the request for the one that still believes it has the keyboard.
  - Kit measures how often, and says whether 91 waits. The coordinator’s view: it need not.
- 2027-01-01T12:30Z The wrong order is the framework’s, and Kit repairs it there for desktop 92 (T3057). Files stays as it is. Desktop 91 lands with this as a known fault: both windows come back, now and then the wrong one in front.
- 2027-01-01T13:08Z The wrong order is not rare: with desktop 91 it is there in every run, on both processors. Kit has proved two causes and repaired both (T3057); the repair is in its whole run and goes into desktop 92. On image 41 all windows come back, in the wrong order.
- 2027-01-01T13:10Z On main with desktop 91 (761176395b), green on both processors. It comes to people with image 41, where it is looked at.
- 2027-01-01T13:28Z Not settled yet: with Kit’s repair the order is right after Command-Q, and still wrong in about half of the rounds when the desktop itself closes the app (T3057, 20 rounds on each processor). Kit looks for the remaining cause.
- 2027-01-01T15:49Z Seen on image 41, x86_64 hosted (runs 53157699799, 53159583470): two windows of different size, folder and view come back after Control-Q, Quit Files in the bar and the dock's Quit, and a closed one stays closed. After the bar's or the dock's Quit the back one comes in front (T3057). File has no Quit.
- 2027-01-01T15:49Z Open Folder after Quit brings the kept windows back and opens Downloads in a new window, but that new window stands behind them in 5 of 5 rounds, so the asked folder does not get the keyboard. Likely the same fault as T3057 (order of creation), to be looked at again on image 42. arm64 not seen.
- 2027-01-01T15:49Z checked: After Quit, by every way to quit, the next opening brings back all windows that were open, and none that was closed before
- 2027-01-01T16:33Z Image 41, x86_64: windows, places, folders and views are back after every way to quit, and a closed window stays closed.
  - What comes back beside a folder asked for after Quit: all windows that were open, and the folder’s own. That is right. But the folder’s window comes behind the others, 5 of 5. Told to Kit beside T3057.
  - Seen again on image 42.
- 2027-01-01T17:01Z M1 Air, image 41: after Quit each of Files’ windows is back at its own size and folder. So both processors have it. Left: the folder asked for from the dock after Quit comes in front, on image 42.
- 2027-01-01T17:02Z The order of the windows after the desktop’s own Quit is repaired in desktop 93 (T3057): 40 of 40 on both processors, by Kit.
- 2027-01-01T17:25Z Image 42 (desktop 92), x86_64 hosted, runs 53170914200 and 53170918071: Open Folder on Downloads after Quit puts the folder's window in front, 5 of 5 rounds (5 of 5 behind on 41), the kept windows beside it. Order after Control-Q, the bar's Quit and the dock's Quit was kept in every round.
- 2027-01-01T17:31Z Image 42, x86_64: the folder asked for from the dock after Quit comes in front, with the windows that were open beside it, 5 of 5 (53170914200, 53170918071).
- 2027-01-01T17:31Z checked: Files opened by Open Folder or a document after Quit: what comes back beside it is decided and checked
- 2027-01-01T17:31Z checked: Seen on an installed image, on both processors
- 2027-01-01T17:31Z done
- 2027-01-01T18:01Z Image 42: a mismatch of views after Open Folder, seen in two of my programs (runs 53173011827, 53175497639), is my programs pairing a window with another's tree; the program that pairs them by title and size (run 53170914200) finds every view kept.

## Result

After Quit, Files opens again with every window that was open, each at its size and folder, and none that was closed before. Seen on the M1 Air and the test PC with image 41. A folder asked for from the dock after Quit comes in front (image 42). Which window is in front after the desktop’s own Quit is T3057, repaired for desktop 93.
