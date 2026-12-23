---
date: 2026-12-22
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-22

## In short

Choose Files on the development strip to browse Home. Files follows changes while its window is closed. The installed version is read-only.

Quick Look comes first. Try it with the three sample pictures in T650. T634 shows New Folder and Rename with sample items. Preview has a separate image and PDF design in T643.

## Landed on main

- Files shows every entry, including dotfiles. It sorts folders first, filters names in the current folder and keeps distinct Linux names separate (T117, T484, T526).
- The folder, selected names and sort direction live in SQLite. A window can restore its saved key. The desktop still needs to supply that key on restart (T495, T426).
- Files starts without a window at sign-in. Opening a folder in Home reaches that same process. All 61 Files behavior checks passed on both Linux architectures. OS also checked the installed app on x86_64 and ARM64 (T552, T557, T519).
- A signed Settings provider trial showed a switch, updated it and rolled it back on Linux. It uses sample data. Production providers still need authentication and update handling (T489, T491).
- Onboarding, Task Manager and Terminal have places in the plan. A shell on the host is limited to development images (T461, T464, D502).

## In progress

- In T634, Return on an unchanged name finishes editing. I checked the selection in six focused offscreen views. In `Book list.txt`, typing would replace `Book list`. The Files actions agent has queued the Linux rename checks (T635) and started the Open With controller (T644).
- The Preview agent showed five generated thumbnails and a fallback icon in the list (T524, T642). The sidebar sample follows a redirected Downloads folder (T658). Kit is checking how to read those paths from an account (T660).
- The Files actions agent showed Quick Look in the browser (T650) and in a dialog to attach a picture to a sample Mail draft (T659). Save asks before replacing a name. These designs use sample files. Kit will try two callers and a stalled browser with the portal (T625).
- Preview now shows separate explanations for a damaged image and a locked PDF in the Switch documents sample (T643). OS is designing a shared decoder for Quick Look, thumbnails and Preview (T675). The latest x86_64 trial took 84 ms from a running Node program to the last byte for a 24-megapixel JPEG at 975 × 650. A progressive JPEG took 226 ms. The 100 ms goal runs from the key press to the first visible picture, still unmeasured.

## Decided

- The owner picked Preview after Files and put Quick Look ahead of Preview (T118). Shared protocol adapters will ship as signed Flatpaks with an offline copy (D503).
- A folder outside Home should return an error to the requesting app (D504). The installed image still declines silently. Kit will supply atomic rename without overwriting (D505).
- Defaults belong in both Files and Settings. Settings will offer common choices, a searchable list and direct links from apps (D506).
- Files keeps thumbnails in its own storage (D507). OS is testing temporary directories for each app (T657).
- Quick Look and native Open and Save ship with Files (D508). The dialogs run in Files itself (D509). Revisit that choice if heavy background work leaves them unresponsive.
- Preview starts with viewing images and PDFs (D510). Editing choices come later.

## Waiting on the owner

- Start with Quick Look in T650. T659 shows Open and Save. T634 covers folder actions, T658 the sidebar and T524 thumbnail size and edges. T643 compares Preview windows and toolbar spacing.
- T637 compares [four ways to remember a sort](../../specs/16-files-app.md#folder-sort-options) after the owner suggested keeping changes local and making a default explicit.
- T682 asks whether to keep thumbnails after sign-out. The current backup design includes the Files app folder. A small copy of a picture could survive its removal from the cache.
- T685 asks what 100% means on a high-density display, whether to open the next document in a new window and how to size a PDF.

## Problems and bottlenecks

- All 36 warm reopens showed changed rows on the first presented frame. On 35 of 36 cold starts the list appeared about 45 ms later on the software renderer. Kit T590 covers first presentation. Real graphics timings are pending.
- A Quick Look draw waited almost seven minutes for the shared build lock. Drawing took 2.3 seconds. Kit fixed reuse when the module already matches. A new build for the folder sample waited 21 minutes (T295, T658).
- The owner saw a changing filename over a stale picture. Separate screenshots missed it. In one open panel the agent reproduced a blank image and then showed four correct selections using a temporary change to picture identity. Kit is fixing both failures (T672).
- Kit’s Linux window passed keyboard and pointer checks after fixes to focus and clicks through the panel. Its 16 picture samples matched the selected rows (T102). The shared panel still showed a blank thumbnail in a separate loading example. Files is trying its design in that component on a branch. The main app still needs its own input check.
- A task reply once waited 37 minutes. Independent listeners and idle wake checks followed (T525, T580). After a session interruption 21 agent messages were queued. Both channels were restarted and the backlog read. The backup also requires a live session.

## Next

Check the Quick Look keys with the shared picture fix, connect the confined decoder and measure switching between real files. Try attaching and saving a document while another Files window is busy.
