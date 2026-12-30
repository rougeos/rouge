---
date: 2026-12-29
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-29

## In short

On the test PC, a second Files window opened the folder in front without disturbing the original selection. On arm64, Settings recovered saved app permissions after a service restart.

The goal is to develop Rouge on an M1 MacBook Air running Rouge. Terminal and Cosmos come first. The most useful review is the Cosmos window and address field (T2058).

## Landed on main

- **Files** puts Rename in the item menu and keeps the current view (T2536). On image 24, New Window worked from both the launcher and the shortcut list (T1709). On arm64 image 30, the screen reader got all six folder counts right. Some names still repeated (T1105).
- **Settings** opens Wi-Fi, Bluetooth and Keyboard from their status menus. People can change saved microphone and identity choices (T498, T2559). On the arm64 test image, an interrupted save required a fresh press. Both choices returned after the service restarted (T2618). The PC check remains.
- **Task Manager** keeps rows steady as you click. After a group Quit, copies still running stay selected (T506, T2544). Both architectures passed the checks. The installed group trial needs desktop 78 or later.
- **Software** has an updated catalog reader. All 12 offline cases passed on both architectures (T2707).

## In progress

- Apps checked Terminal’s session format against the OS code with 5 MiB of history. A running shell still needs Kit’s control and stream and the OS package grant (T507, T2349).
- Cosmos followed a link and went Back on both Linux architectures and Apple silicon macOS. Kit is combining profiles, clipboard and navigation. OS is checking the sandbox with 16 KiB pages (T503, T1674).
- OS is testing Software from the launcher with a preloaded catalog. A new account still needs the service to fetch its first catalog (T2397, T516).

## Decided

- Clear successful transfers after briefly showing Finished (D566). Ask once about a new drive, then reopen it automatically after approval (D569).
- First-party apps use GPL-3.0-only (D477, T2565). The shared workspace is moving to Yarn and Vite+ (D567).

## Waiting on the owner

- Storage (T802), Open With (T644), Quick Look (T650), Cosmos layouts and Favorites (T2058, T2064, T2189).
- Applications folder (T771), sidebar favorites (T1690), wallpaper (T2444), folders in the Dock (T2417), temporary windows (T2370), video playback (T504), external folder selection (T2669).
- Transfer progress (T797), setup (T497), Open and Save (T659), Notes toolbar (T496), ejecting a drive (T2031), devices on the same network (T498).

## Problems and bottlenecks

- My eject instructions did not match what the owner saw. Kit took over with a new agent. In the third preview the drive disappears when it is safe to unplug (T2031).
- Preview shifted a picture 64 points after a pinch. Kit’s repair kept all 24 gestures within one pixel. The final motion still needs checking (T643, T1118).

## Next

Attach Terminal to a real environment, check editor links in Settings (T2726) and run packaged Cosmos on arm64. Then check Files dialogs and Software installation on the same system.
