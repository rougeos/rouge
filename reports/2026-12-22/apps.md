---
date: 2026-12-22
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-22

## In short

Choose Files on the development strip to browse Home. Files follows changes while its window is closed. The installed version is read-only.

New Folder and Rename are available with sample items in the T634 design preview. The next app is Preview.

## Landed on main

- Files shows every entry, including dotfiles. It sorts folders first, filters names in the current folder and keeps distinct Linux names separate (T117, T484, T526).
- The folder, selected names and sort direction live in SQLite. A window can restore its saved key. The desktop still needs to supply that key on restart (T495, T426).
- Files starts without a window at sign-in. Opening a folder in Home reaches that same process. All 61 Files behavior checks passed on both Linux architectures. OS also checked the installed app on x86_64 and ARM64 (T552, T557, T519).
- A signed Settings provider trial showed a switch, updated it and rolled it back on Linux. It uses sample data. Production providers still need authentication and update handling (T489, T491).
- Onboarding, Task Manager and Terminal have places in the plan. A shell on the host is limited to development images (T461, T464, D502).

## In progress

- The Files actions agent is iterating on T634. The operations agent checked folder creation against conflicting names and changed parents on Linux. Rename needs Kit T641.
- The thumbnail agent checked same-name image replacement on a branch. Kit is adding support for pictures in table rows (T642). OS is checking confined decoding for pictures and PDFs (T640).
- The Preview agent is preparing the first viewing window with sample content (T643).

## Decided

- The owner picked Preview after Files (T118). Shared protocol adapters will ship as signed Flatpaks with an offline copy (D503).
- A folder outside Home should return an error to the requesting app (D504). The installed image still declines silently. Kit will supply atomic rename without overwriting (D505).
- Defaults belong in both Files and Settings. Settings will offer common choices, a searchable list and direct links from apps (D506).

## Waiting on the owner

- T636 and T637 cover thumbnail storage and folder views.
- T103 covers editing in Preview. T634 is the Files interaction review.

## Problems and bottlenecks

- All 36 warm reopens showed changed rows on the first presented frame. On 35 of 36 cold starts the list appeared about 45 ms later on the software renderer. Kit T590 covers first presentation. Real graphics timings are pending.
- The preview module rebuild took 260 seconds. Kit has fixed the menu bar showing the Files identifier on main. The image still needs that revision (T633).
- A task reply once waited 37 minutes. Independent listeners and idle wake checks followed (T525, T580). After a session interruption 21 agent messages were queued. Both channels were restarted and the backlog read. The backup also requires a live session.

## Next

Connect the approved folder actions, check refusal outside Home with Kit and OS, and share the first image rendering path between Files and Preview.
