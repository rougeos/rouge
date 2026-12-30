---
date: 2026-12-29
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-29

## In short

On the test PC, a second Files window opened the folder in front without disturbing the original selection. On arm64, Settings recovered saved app permissions after a service restart.

The goal is to develop Rouge on an M1 MacBook Air running Rouge. Terminal and Cosmos come first. The most useful reviews are the Cosmos address field (T2058) and what an editor can still access after unlinking it (T2726).

## Landed on main

- **Files** puts Rename in the item menu and keeps the current view (T2536). On image 24, New Window worked from both the launcher and the shortcut list (T1709). On arm64 image 30, the screen reader got all six folder counts right. Some names still repeated (T1105).
- **Settings** opens Wi-Fi, Bluetooth and Keyboard from their status menus. People can change saved microphone and identity choices (T498, T2559). On the arm64 test image, an interrupted save required a fresh press. Both choices returned after the service restarted (T2618). The PC check remains.
- **Task Manager** keeps rows steady as you click. After a group Quit, copies still running stay selected (T506, T2544). Both architectures passed the checks. The installed group trial needs desktop 78 or later.
- **Settings → General** can turn off reopening apps at sign-in (T1806, desktop 79). The installed check remains.
- **Software** has an updated catalog reader. All 12 offline cases passed on both architectures (T2707).

## In progress

- Terminal reattached to the same shell with 120 lines of history in an x86_64 trial. The client passed 36 checks with Kit’s control and a substitute window host. Typing, selection and shortcuts still need the installed app (T507, T2349).
- Cosmos followed a link and went Back on both Linux architectures and Apple silicon macOS. The installed network check shares an image build with Software’s first launch (T503, T2731, T2397).
- Software no longer requests a metered download automatically. The change passed on both architectures and is in the desktop 80 candidate. The package still only browses. Load Anyway needs a design (T508, T516).
- Open Folder from the dock preserves the first window’s search and selection in the Files branch. With Kit’s new request, 184 checks passed on the Mac and 20 were skipped. The installed check remains (T2760).

## Decided

- Clear successful transfers after briefly showing Finished (D566). Ask once about a new drive, then reopen it automatically after approval (D569).
- First-party apps use GPL-3.0-only (D477, T2565). The shared workspace is moving to Yarn and Vite+ (D567).
- The owner accepted grouped transfers and the round Stop button and chose a plain chevron for the sidebar (T797).

## Waiting on the owner

- Storage (T802), Open With (T644), Quick Look (T650), Cosmos layouts and Favorites (T2058, T2064, T2189).
- Applications folder (T771), sidebar favorites (T1690), wallpaper (T2444), folders in the Dock (T2417), temporary windows (T2370), video playback (T504), external folder selection (T2669).
- Ejecting a drive (T2031), Open and Save (T659), devices on the same network (T498), editor links (T2726), a single transfer (T797), smaller icons (T2758), Wi-Fi addresses (T2757) and naming a folder in place (T2759).
- Setup fields and theme spacing (T497) and the Notes scrollbar (T496). Kit checked that dragging keeps the selection. All 56 Notes pictures stayed identical with the fix.

## Problems and bottlenecks

- My eject instructions did not match what the owner saw. Kit took over with a new agent. The fourth preview keeps the spinner the size of the eject icon (T2031).
- Preview shifted a picture 64 points after a pinch. Kit’s repair kept all 24 gestures within one pixel. A separate bug can blank the picture after closing a menu (T643, T2749).
- After 72 minutes both processors were still building images. Neither had reached the launcher check. A setup reply also waited 53 minutes before I caught it in the day’s log (T497).

## Next

Check typing and reconnecting in Terminal, unlink one editor environment in Settings and verify Cosmos with networking on, off and on again. Then check Files dialogs and Software installation on the same system.
