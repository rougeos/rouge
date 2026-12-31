---
id: T295
title: Design loop: a preview window with hot reload for visual work, verification only after the design is right
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-21
updated: 2026-12-28T01:38Z
---

## Goal

The owner, 2026-12-21:

"Not something we need right this second, but we're going to need a way for quick feedback iterations when it's things more visual like the lockscreen.

I want the ability to have an agent work on something, see the result maybe in a new window through HMR, and have changes land in a matter of seconds, without needing CI/main/merge/etc."

"That way we can validate the design and only THEN do the verification work."

So, for visual work, two phases in this order: the design is settled with the owner in a loop of seconds, and only then come the checks, the workflow run and the landing.

What exists already:

- The canvas hot-reloads TSX and CSS in about a second, from the checkout it was opened from.
- A git worktree gets a canvas of its own on the Mac (its own native module, run folder, state and log), so a window opened from an agent's worktree shows that agent's edits as it saves them, beside the owner's canvas and without touching it.

What is missing:

- A rule and a command for it: who opens the preview window (until now agents may open no window on the owner's Mac, and the owner had asked for no second canvas beside theirs; this request changes that for this use), on which entry, and how it is closed.
- A way for the owner's remarks to reach the agent in seconds (through the coordinator today).
- What is drawn in Rust (the lock screen's scene, the liquid pill) does not hot-reload: a change is a native build of one to several minutes. It needs its values adjustable live (sliders in the entry, written back to the code when settled) and, if it can be done, shaders loaded again without a rebuild.
- The switch from the first phase to the second: what 'the design is right' hands to the verification work.

## Done when

- [x] A written way of working for visual tasks: design in a preview window first, checks and landing after the owner says the design is right
- [x] One command opens a preview canvas from an agent's worktree on a named entry, and closes it
- [ ] A Rust-drawn scene's values can be adjusted live in the preview, without a rebuild
- [x] Tried on one real round (the lock screen), with the time from a remark to the change on screen measured
- [x] The owner has used it

## Log

- 2026-12-21T04:34Z Owner, 2026-12-21, on how the remarks travel: 'For the fast feedback thing, I don't want to have to go into the subagents conversation. So maybe in that case we open a canvas that contains ONLY what we're working on, and we add a back and forth panel to the right (in the window) that lets me reply directly there and have some back and forth with the agent, but only within the context of that one change.'
  - So the preview is a window of its own that shows only the entry being worked on, with a conversation panel at its right: the owner writes there, the agent answers there, and the exchange is limited to that one change.
  - The coordinator's design for the first stage: the thread is a file under the gitignored build/ that the window appends to and the agent waits on (as the Tasks app writes an answer into a task file); what the owner decides in it is copied into the task's log, so it is not lost with the window; anything outside the change (another task, a permission, a landing) goes back to the coordinator.
  - Started now as a first stage (the window, the panel, the thread, the commands); live values for scenes drawn in Rust are the second stage.
- 2026-12-21T04:34Z started
- 2026-12-21T04:36Z Owner, 2026-12-21, two more remarks on the design: 'Actually, can we make it part of the tasks app? Directly as part of a decision can be a built-in canvas that shows the thing interactively?', then: 'Or maybe a button to open that focused canvas. (So that we don't have to restart the tasks app)'.
  - The design the coordinator takes from the three remarks: the decision lives in the Tasks app, as a task; that task has a button that opens the focused canvas, a window of its own showing only the entry being worked on, run from the agent's worktree with hot reload.
  - The back and forth is one thread per task, shown in the task and as the panel at the right of the focused canvas, so the owner answers where they are looking.
  - The owner opens the window with the button, which settles who opens it; a separate window also means work in progress cannot take the Tasks app down, and a change drawn in Rust can run on its own native module.
  - The Tasks app is restarted once to gain the button, and not again for each design.
- 2026-12-21T04:37Z Owner, 2026-12-21: 'And subagents can update the task directly as they make iterations.'
  - So the thread is part of the task file itself, written by the agent at each iteration and by the app for the owner, and the task shows the latest iteration; given to the agent.
  - An agent is at work on the first stage: the preview field and thread commands in the task tool, the focused canvas with the thread at its right, the Tasks app's button, the way of working written down.
- 2026-12-21T04:38Z Owner, 2026-12-21: 'The button in the tasks app could just be a command to run. That way it can either start the canvas in the target worktree, or open a web page when it's a claude artifact (like for icons).'
  - Taken as: the button opens the thing to look at, of whatever kind. The coordinator's two rulings on how: the task names a target of a known kind (a canvas entry on a branch, or a web page) and the app maps each kind to one fixed action, so that pressing the button never runs free text from a file that any agent can write; and a private page's address stays in an untracked local file, the task file holding only its name, since task files are public.
  - Given to the agent.
- 2026-12-21T04:39Z started by the design-loop agent (kit/t295-design-loop): reading the task tool, the canvas and the Tasks app.
  - Folded in the coordinator's two rulings from the owner's later remarks: the thread is a section of the task file, written only through tools/task; the button opens a typed target (canvas: a branch and entry titles; page: a short name in the task, its address in an untracked file under build/).
- 2026-12-21T04:53Z (a) the task tool: preview and thread, with tests (37 pass, python3 tools/task_test.py); pushed as 4318bbe0 on kit/t295-design-loop.
  - The thread is the task's '## Thread' section (after Answer): owner, agent, 'agent, state' and 'agent, iteration N' entries, further lines as in the Log.
  - An iteration sets waiting: the owner (the inbox); the owner's remark removes it unless a Choice is still open. No other field added; the only new field is preview.
  - thread wait prints the owner's messages since the agent's last entry and posts the state 'seen', so a second wait does not print them again.
  - A page's address is kept in build/preview/targets.json of the main checkout (mode 600), never in the task file.
- 2026-12-21T04:53Z (a) the task tool: preview and thread, with tests (37 pass, python3 tools/task_test.py); pushed as 4318bbe0 on kit/t295-design-loop.
  - The thread is the task's '## Thread' section (after Answer): owner, agent, 'agent, state' and 'agent, iteration N' entries, further lines as in the Log.
  - An iteration sets waiting: the owner (the inbox); the owner's remark removes it unless a Choice is still open. No other field added; the only new field is preview.
  - thread wait prints the owner's messages since the agent's last entry and posts the state 'seen', so a second wait does not print them again.
  - A page's address is kept in build/preview/targets.json of the main checkout (mode 600), never in the task file.
- 2026-12-21T05:08Z Part (b) written, not yet tried on a screen:
  - kit/apps/canvas/dev/preview-mac --task ID (from any checkout): reads the task's preview with its own checkout's tools/task, finds the branch's worktree, brings an open window forward or runs that worktree's dev/focus-mac; --close closes it. Its state for the Tasks app is in build/preview/<ID>/status.json of the main checkout.
  - dev/focus-mac: builds the worktree's native module only when its Rust inputs differ (dev/addon-inputs stamps a module with the hashes of the files Cargo's dep-info lists; KIT_ADDON_REUSE in build-mac clones a matching module), then runs the canvas in focus mode with its own state, socket and control session.
  - Canvas entries with fakes: 'Tasks: a design round', 'Tasks: a design round's button and field' (closed, building, open, failed, page, page whose address is missing, sending, refused) and 'Focused canvas: the thread panel'.
  - kit/docs/design-rounds.md (the two phases, proposed AGENTS.md lines) and kit/docs/proposals/live-scene-values.md (the second stage, about two days).
  - Checks: tsc clean, Tasks tests 44/44 (a new one runs tools/task thread owner through the app's writer), tools/task tests 37/37, component structure 5/5.
  - Asked the macOS test VM's other users for a screen slot; building this worktree's native module meanwhile.
- 2026-12-21T05:23Z Tried in the macOS test VM (macOS 27; slot arranged with t293-typing, 05:14 to 05:22 UTC):
  - preview-mac --task T295 opened the focused canvas from the branch's checkout: Text field and Button only, the switch between them, light/dark and zoom, the thread at the right, the task's id and title as the window's title. 32 to 36 s to the first frame in the VM (its GPU is slow to start; the full canvas on the laptop reaches its first frame in about 6.5 s by its own log). The native module was not rebuilt: its Rust inputs matched a stamped module (0.7 s on the laptop for the same check).
  - An iteration posted with tools/task thread showed in the panel within the 2 s re-read. The owner's remark typed in the panel and sent with Command-Return or Send went to the task file; tools/task thread wait returned 0.5 s after Command-Return.
  - A saved edit to the shown entry was applied 0.1 to 0.2 s after the save (the canvas log's refresh), and showed in the next picture.
  - Typing D in the panel's field typed a d and left the appearance alone.
  - Closing the window ended its process.
  - Not working: bringing the open window forward. macOS 27 refuses it from another process (from a helper, and from a child of the frontmost app). Docs and the button's line no longer promise it; it needs the window itself to take the activation the Tasks app yields (native work, not done).
  - Fixed on the way: the window ended with the terminal that started it; focus-mac now starts it in a session of its own. Socket paths shortened (they went past macOS's limit from a worktree).
  - Native build measured on the laptop: a worktree's first build after the main checkout's took 202 s (the workspace's own crates; nice 15). A clone of the shared target's release folder (18 GB, about 15,800 files) takes 6 s and no space.
- 2026-12-21T05:23Z checked: A written way of working for visual tasks: design in a preview window first, checks and landing after the owner says the design is right
- 2026-12-21T05:23Z checked: One command opens a preview canvas from an agent's worktree on a named entry, and closes it
- 2026-12-21T05:56Z Parts (a) to (e) pushed on kit/t295-design-loop (head 4c2cdc6c). Run 50734850294 passed on f068dd48 (arm64: build, unit and pictures, conformance, both behaviour shards); 4c2cdc6c only moves two canvas entries onto Row and Column and keeps the Tasks app's environment out of the preview window.
  - Reported to the coordinator: the commands, the measurements, and that bringing the open window forward does not work on macOS 27.
  - Also reported: land the tools/task commit first, because main's validate rejects the preview field; and that a target folder per worktree is worth it only for a branch that changed Rust.
  - Waiting on the coordinator's own trial on the lock screen's branch.
- 2026-12-21T06:05Z Merged main into the branch (f7db749d) as the coordinator asked; the branch lands whole.
  - A worktree whose module cannot be reused now builds in a target folder of its own, build/kit-mac/target-<worktree>, an APFS clone of target-main's made on its first build. The main checkout's folder is never built by a branch.
  - Measured: clone plus the first build of the workspace's own crates, 1 min 56 s; the next build 0.5 s. The main checkout's next build removes the folders of worktrees that are gone (tried on a scratch folder; target-main is never removed).
  - design-rounds.md says where a branch's build goes and how its folder is removed, and lists bringing a preview forward as an open item.
  - Pushed 2606b566; run 50739893026 started.
- 2026-12-21T06:31Z Run 50739893026 passed on 2606b566, the branch's head with main merged in. Reported to the coordinator for landing.
- 2026-12-21T06:32Z Merged main again (b594bf8b): the one conflict was taskList.tsx. The row keeps main's tint, ink and sel; my two additions are re-applied on them (the iteration first in meta, the same suffix on label). Pushed with [skip ci]; the checks are running on the remote machine (typecheck, structure, the Tasks tests and behaviour, the tool's tests, the design-round pictures).
- 2026-12-21T06:39Z Remote machine at b594bf8b, all passing:
  - build, typecheck, structure 5/5, Tasks tests 45/45, tools/task tests;
  - Tasks behaviour 96 PASS, 0 FAIL;
  - the three design-round pictures.
  - Pushed 87da9d34 (the preview window no longer takes the Tasks app's minimum size); run 50744407836 started.
- 2026-12-21T07:05Z Run 50744407836 passed on 87da9d34, the head with main merged in. Reported to the coordinator for landing.
- 2026-12-21T07:07Z Stage one is on main as 32c3614e (run 50744407836 read by the coordinator, 7 of 7; the coordinator read what the button runs: never a string from the task file, only the focused canvas script of a worktree that has the named branch checked out on this machine, or the default browser on an https address kept in an untracked file).
  - The rules for design rounds are in AGENTS.md (4ea94b7c).
  - Not yet done: the owner's Tasks app is still the earlier build, so the button is not on screen yet; it is restarted with the next module rebuild, when the owner has nothing unsent in it. The first round is set on the next visual change the owner asks for.
- 2026-12-21T08:54Z First real round (T310, the lock screen): the owner pressed Open Preview and the window opened in 1.4 s. The owner: 'For the quick preview window: it's great, just one thing: on mac the window layout is a little messed up, and I can't drag the window.' Cause: the Tasks app's launcher sets KIT_TITLE_BAR=hidden in its own environment and the preview inherited it. Fixed on main as 9c557451 (focus-mac unsets it) and merged into the round's branch. Not seen by the coordinator on screen: the owner's next press is the check. The status file kept 'open' with a dead process after the window was closed: to look at.
- 2026-12-21T09:07Z Measured on the first real round (T310, 2026-12-21): the owner's first remarks at 08:59Z, iteration 2 on screen at 09:01Z, iteration 3 at 09:02Z; a second remark at 09:03Z, its iteration at 09:05Z; a change in the shader (a rebuild) at 09:07Z. So two minutes from a remark to its iteration for interface changes, with no push, run or landing. Three rounds run at once (T310, T203, T283).
- 2026-12-21T09:08Z checked: Tried on one real round (the lock screen), with the time from a remark to the change on screen measured
- 2026-12-21T09:08Z checked: The owner has used it
- 2026-12-21T09:36Z The owner, in T283's thread: 'When you say "waiting for", are you waiting for me, or waiting for something to compile?' An iteration's last line now starts 'your turn:' (docs on main, 74cff986; the four rounds' agents told).
- 2026-12-21T09:51Z A cost of each round, seen 2026-12-21: the off-screen picture tool in a fresh worktree does not reuse the main checkout's native module even when the worktree changed no Rust, and compiles the workspace again (about four minutes at low priority, and a build folder of its own each time). To fix in the tool: reuse a module built from the same Rust inputs (a hash of the crates, the lock file and the pin), whichever worktree built it.
- 2026-12-21T09:52Z A second cost of the rounds, from the lock screen's agent (2026-12-21): the native build's lock is taken on the shared build folder, not on the worktree's own, so one worktree's build made another worktree's picture wait three minutes though they share nothing. With the first (no reuse of a module built from the same Rust inputs), both to fix in the build script.
- 2026-12-21T11:07Z Tool gap seen in a new round (T337): a fresh worktree has no node_modules, so the agent can neither type-check nor draw its entry before the owner's first Open Preview (which installs them). The agent ran the JavaScript half of build-mac itself (npm ci in its own worktree, under nice, with the same lock stamp), announced first; allowed for a round, since the preview does the same. To fix in the tools: a documented 'prepare' step for a round's worktree (the JavaScript install only, shared across worktrees where the lock file is the same).
- 2026-12-21T11:11Z Fault found and fixed (6672807a): a preview started from the Tasks app inherited the main checkout's build folders (the app exports them to what it starts), so the branch's canvas took target-main/addon-main for its own.
  - Each Open Preview replaced the main checkout's native module and its stamp with the branch's (seen: main's module was the lock screen branch's, from before the fade truncation landed), and a preview that had to build would have built the branch's Rust into the main checkout's target folder.
  - Found by the dropdowns agent's premise check (its worktree, equal to main, matched no module).
  - The launcher now clears those variables before it starts the branch's canvas; the main checkout's module is put back from its own 10:43Z build with a true stamp; each open round's saved settings are copied to its worktree's state folder.
  - A preview's sockets are from now on under the worktree's own run folder (build/kit-mac/run-<worktree>/p-<task>.i and .c), no longer under the main checkout's.
  - Not yet seen with a real press: the next Open Preview is the proof.
- 2026-12-21T12:05Z Tool gap seen again (T291's round): a snapshot from a fresh worktree run without KIT_ADDON_REUSE=1 compiled the workspace's crates (86 s) though the main checkout's module matched. The reuse should be the default for snapshot-mac from a worktree, as it is for the preview.
- 2026-12-21T12:52Z Tool fix landed on main (7dc75aff, found by the pill-end round's agent): the Mac build's local renderer override now patches every renderer crate the workspace pins, where patching one gave two copies of the renderer's crates and a failed build. Read by the coordinator; a build without the override is untouched.
- 2026-12-22T15:34Z A fault found and fixed, 2026-12-22: the owner pressed Open Preview on several tasks and nothing happened ("Did we break the tasks app? Clicking open preview doesn't work anymore.").
  - Cause, reproduced by the coordinator by running the launcher by hand: its first line read the first worktree with a pipeline that ends early, under pipefail; once the list of worktrees outgrew a pipe (211 worktrees), the script ended with status 141 before doing anything, and the Tasks app discards the script's output, so nothing was shown.
  - Fixed on main in the launcher and in the Tasks app's two start scripts, which had the same line. Still open: a launcher that ends before writing its state shows nothing in the app, and 211 worktrees is itself a leftover to clear.
- 2026-12-23T06:47Z Apps measured T650 on 2026-12-23 with a worktree whose own native module already matched. With KIT_ADDON_REUSE=1, snapshot-mac queued on the shared build lock and completed in just under seven minutes. No rebuild was needed.
  - The snapshot report shows 2,314 ms for both appearances and no error. Open Preview calls the same build helper. Its wait was not timed.
  - Please check whether a verified matching module in the current worktree can be used before taking the shared build lock. Keep the checks for changed inputs and a concurrent replacement.
- 2026-12-28T01:38Z Back in the queue: what is left is to change a Rust-drawn scene's values live in the preview. No round has needed it since the lock screen's. The next round over a scene drawn in Rust takes it along.
