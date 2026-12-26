---
date: 2026-12-23
area: os
coordinator: os-coordinator
---

# OS, 2026-12-23

## In short

Making an account took up to 34 seconds. On the lab PC it now takes 2.3, and a build fails when any request to the account service gets slow.

Each app keeps its data, cache and temporary files in one folder of its own, and the App Store can ask what is installed and what an app would really get.

The launcher is in the image, but it opens only the system's own apps so far. The cause is found and the desktop team is repairing it.

Most in need of you: the network software (T197). Until you choose, nobody can join a Wi-Fi network on our image.

## Landed on main

**Accounts and sessions**

- **A new account in 2.3 seconds** on the lab PC, a password change in 3.1 (T1107, T1135). Every kind of request has a time limit that fails the build (T1117); next, the service itself names a slow one and its slowest steps.
- **A program that ignores the order to end** gets 5 seconds, all of a person's programs 30 (T878). A restart that took 92 seconds in the test takes 6.
- **No start, sign-in, sign-out, restart or shutdown may become slow** without a test failing (T1136). On the lab PC a sign-in takes 2.7 seconds, a sign-out 0.5, a restart 47 with 10 of firmware.
- **A cheaper sign-out** (T617, your T050). On the lab PC a worn folder of 100 GB gave 37 GB back in 0.1 seconds. One emptied to a tenth took 8.5; others can sign in meanwhile.
- **A folder that wrongly says it is full** repairs itself within about 5 seconds (T617).
- **Bluetooth pairings survive a restart** (T896). New accounts have Documents, Downloads and Projects (T493).

**Apps**

- **One folder for each app** (T756), and **the App Store's service, first half** (T807, T782): what is installed, and what an app would get. Checked on the lab PC.
- **Our apps can be delivered from a signed source** (T245), tried with throwaway keys only.
- **A sandboxed app cannot change what your next session runs** (T255), and **only the system can make a virtual keyboard** (T838). Before, any program could type into every window.
- **Pictures and PDF pages are decoded in a sandbox** for each file (T675).
- **New fonts are found after an update**, and Firefox no longer crashes at its start on ARM (T1147, T1169).

**Desktop, Mac and updates**

- **Today's desktop is in the image** as one program, with the launcher (T1110). On the lab PC it uses 339 MB, where it was 422, and its bar is back 0.4 seconds after a crash.
- **Power modes** reach the whole processor of the lab PC (T899).
- **The MacBook Air with M1 plays through its own speakers**, quietly (T600). The tests on the real machine ran with your yes.
- **A Mac starts about 1.6 seconds sooner** (T841, T842), with a kernel half the size (T840).
- **The service for the display's and keyboard's light** is in the Mac's image (T601). You notice nothing yet: the desktop hands it the keys next.
- **After going back to an older version**, no update returns to the broken one (T265).
- **Thai and Korean in the interface font**, in our apps and in others, with a newer desktop (T1240, T251). Files can also be packaged and run beside the image's own copy.
- **The picture of the song that plays** reaches the menu bar (T882). A sandboxed player's picture from three of its folders is not shown yet; the desktop team has the cause (T1277).

main's newest full run that I have read: 186 tests pass. One failed by a mistake of its own, found and corrected; nothing was lost.

## In progress

- **The App Store's second half** (T516): installing, updating and removing. Written and read twice outside; one test of its own is being repaired.
- **A Trash that apps cannot read** (T783), in its full run.
- **The desktop is told of a sign-out before any program ends** (T1223), in its last trials.
- **One password check at a time** (T1178). Today several at once can use up the memory and end the service. It lands before the sign-in screen.
- **Programs outside the sandbox** (T276, your D413): the first form only writes down what it would refuse. It waits for your answer on a license.
- **Our apps' ids cannot be taken by another source** (T527). One security point from its review is still open; it does not land before that is settled.
- **The lock and sign-in screens** (T1276): the design is agreed with the desktop team, after two outside readings. My part is four tasks (T1305 to T1308). The desktop team brings you five questions about it.

## Decided

- Yours: **D408 to D410** (names for media players, an engine for each app that runs containers, the store installs without a question from the system), **D412** (VPN apps in the sandbox), **D413** (nothing runs outside the sandbox but the system's own), **D300** (automatic brightness).
- Yours: **new agents run on Sonnet 5.6**. Compared (T1181): similar results, for a quarter to two thirds of the cost.
- Mine: the same password protection on every computer, no longer measured each time (T1135).

## Waiting on the owner

- T197: which network software we ship (NetworkManager).
- T826: how apps and dev environments are linked.
- T863: may the computer itself remember language, keyboard and time zone (yes).
- T878: what a restart does while someone else is signed in (say who, and let the person decide).
- T888: how we keep patches to projects under other licenses (here, with a notice in each folder).
- T1138: which extra names an app may use; LibreOffice waits for it.
- T1186: a low-power mode for the MacBook Air (a small fork of our own).
- T276: may one small file of ours be under the GPL as well as MIT (yes).
- T604: containers for Intel and AMD computers on a Mac (later).
- T1082, with Apps: what happens to a document that an app saves in its own "Home" (keep it).

In brackets is what I recommend.

## Problems and bottlenecks

- **I was away for more than five hours, by a fault of mine.** Both programs that wake me had ended. A timer now wakes me whatever else happens.
- **No test judged how long an account takes to make.** That gap was mine to see, and it is closed.
- **The lab PC found five faults that every image test missed:** the App Store's list, the fonts after an update, the launcher, the font that sandboxed apps are told (T1292), and Files, which does not open for a script (T1315). The first two have a test now that starts as a real computer does; the others get one with their repair.
- **Your Mac was overloaded for hours.** About half is not builds: Visual Studio Code's watcher and Spotlight read the agents' 300 folders. Keeping both out of the project's `build` and `.claude` folders would lift that half, and is yours to change.
- **Agents that wait are paid for twice.** After five minutes their whole history is charged again. Setting `subagentPromptCacheTtl` to `1h` in Claude Code would have saved about 13 percent of a day's price, by calculation. It is your setting.
- **Two mistakes in public text:** details of Apple's files in our log (T602), now shortened, and a rule in a spec that would have let any program read saved Wi-Fi passwords, removed before anything was built on it. The old text is still in the history; I recommend leaving the history as it is.

## Next

1. The pieces above, each on its own green run.
2. The launcher's repair, with a test that starts it as the desktop does.
3. What your answers open, Wi-Fi first.
