# Design rounds: the look first, the checks after

How a visual change (the lock screen, an overlay's motion, a control's look) is designed with the
owner in a loop of seconds, and only then checked and landed. Proposed in T295; the task tool's side
is in [specs/14-task-board.md](../../specs/14-task-board.md), "Previews and the thread".

The owner, 2026-12-21: "I want the ability to have an agent work on something, see the result
maybe in a new window through HMR, and have changes land in a matter of seconds, without needing
CI/main/merge/etc."

"That way we can validate the design and only THEN do the verification work."

"I don't want to have to go into the subagents conversation. So maybe in that case we open a
canvas that contains ONLY what we're working on, and we add a back and forth panel to the right
(in the window) that lets me reply directly there and have some back and forth with the agent,
but only within the context of that one change."

Then: "Or maybe a button to open that focused canvas. (So that we don't have to restart the tasks
app)", "The button in the tasks app could just be a command to run. That way it can either start
the canvas in the target worktree, or open a web page when it's a claude artifact (like for
icons).", and "subagents can update the task directly as they make iterations."

## The two phases

**1. The design, with the owner.** The agent works on its branch in its own worktree and shows the
work in the focused canvas, a window the owner opens from the task. Each save shows in about a
second; nothing is pushed, run or landed to show a change. Between saves the agent checks only what
keeps the window useful: the type check of what it changed (`yarn tsc -p .` in `kit/`) and that the
entry draws (its own headless canvas, `kit-canvas start` and `shot`, or `snapshot-mac --only`). A
movement is looked at with `kit-canvas film` ([pictures.md](pictures.md#a-movement-kit-canvas-film);
on a Mac `film-mac`), never by starting a window. The
owner answers in the thread; the agent answers there and posts an iteration each time something new
is on screen. This phase ends when the owner says the design is right.

**2. The verification.** Once the owner has said so, the design is frozen: the agent writes the
checks (pictures, behavior, the measured values), runs the workflow on its branch and reports for
landing as for any other work. A change the owner asks for after that is a new round.

What "the design is right" hands from the first phase to the second, written in the task's log by
the agent:

- the owner's settled remarks, in the owner's words, with when they were said (the thread itself
  is not the record: it may be long, and it holds the steps on the way);
- the entry as it stands (its group and title, the branch and the commit);
- the values chosen (sizes, colors, durations, a scene's numbers), so the checks hold those values.

## Setting up a round

The coordinator (or the agent, if its brief says so) names the entry and the branch in the task:

```sh
tools/task preview T232 --branch kit/t232-scene --entry "Lock screen" [--entry "Lock screen: wrong password"]
```

The task's details in the Tasks app then show **Open Preview**. Pressing it runs
`kit/apps/canvas/dev/preview-mac --task T232`, which:

- finds the worktree that has the branch checked out on this machine (`git worktree list`);
- builds that worktree's native module if it needs one: none when its Rust inputs are those of a
  module already built (one on this machine, cloned in a second, or the one main's workflow keeps,
  fetched in a few), the workspace's own crates when the branch changed Rust, longer when the
  renderer's pin moved, and the builds that stand in line before it. The
  button says "Building the branch's native module, about N minutes left" meanwhile;
- opens the focused canvas from that worktree: only the named entries (a switch between them when
  there are several), light or dark and the zoom, the entry's own controls, hot reload, and the
  task's thread at the right. The window's title is the task's id and title.
  An entry's knobs are a row of controls under the toolbar. The coordinator opens the entry as the
  owner will, and looks, before posting it.

While it is open, the button cannot yet bring it forward (an open item, below): the window is
found in the Dock or with Command-Tab ("node"). Closing the window ends its process. It is a
process of its own: it never stops or replaces the owner's canvas, the Tasks app or their native
module, and an error in the work in progress cannot take the Tasks app down. The script can be run
by hand the same way (`--close` closes it).

A round on a web page (a published page of icons, say) names the page instead:
`tools/task preview T240 --page "App icons: the first set" --url https://…`. The task file holds the
name only; the address stays in `build/preview/targets.json` of the main checkout, which is not
tracked, since the repository is public. The button reads **Open Page**. A page on claude.ai opens in the
default browser, where the owner is signed in; any other opens in the window a website's preview
has, with the thread at its right. For a published page, an iteration is "the page
is updated: look again"; the coordinator republishes the page, agents do not.

A page can also be a project on this machine, outside this repository:
`tools/task preview T240 --page "The new site" --dev-server <its folder> --route /docs` (`/` when
`--route` is left out). The folder and the route go into the same untracked file, never into the task
file. The preview runs the project's Vite and ends it when the window closes; the command refuses a
folder with no `package.json` or without Vite already installed.

A branch made before T295 landed has no focused canvas: merge `main` into it first.

**The canvas itself comes from `main`, before each iteration.** A preview runs the round's own branch, so
a fix to the canvas (its zoom, its panning) does not reach the owner's window until the branch has it
(2026-12-23: a fix had been on `main` for two hours, and all but two of the open rounds were without it;
the owner: "It's slowing down my reviews."). `tools/task thread iteration` compares the branch's
`kit/apps/canvas/src` with `main`'s, as last fetched, and posts nothing while a repair is missing: it
names each commit and prints the command that takes it, to run in the branch's worktree (T823):

```sh
git diff <commit>^ <commit> -- kit/apps/canvas/src | git apply --3way --index
```

A commit that changed the canvas together with the framework is not asked for, only told: it comes
with a merge of `main`, and its canvas part alone may import what the branch does not have.

It is TypeScript only: no merge of `main`, no native build. Look at the window again before posting. A
round about the canvas itself, which has rewritten the same lines, posts with `--older-canvas`; the
thread then says that its canvas is older.

An error that nothing catches no longer blanks the window (T823): the canvas is mounted again, and if
it throws again the window shows the error until the next save. The log
(`build/kit-mac/preview-<ID>-<worktree>.log`) has it after `uncaught`. A branch from before T823 has
neither: there, `touch kit/apps/canvas/src/focusCanvas.tsx` brings a blank page back.

**Where a branch's build goes.** A worktree's native module is reused without a build when its
Rust inputs are those of a module already built (`dev/addon-inputs` stamps each module with the
files Cargo read for it, its features and its settings), on this machine or by main's own workflow
(`dev/addon-prebuilt`; [ci.md](ci.md#the-module-main-keeps)). A branch that changes Rust has its
module built on a hosted Mac instead: after the push, `kit/tests/tools/ci module --branch kit/NAME`
(about four minutes), then Open Preview fetches it. When it has to build, `build-mac` says
how long the last builds of the kind took and which worktrees it waits for (`dev/addon-queue`), and the worktree gets a target folder of its own,
`build/kit-mac/target-<worktree>`, cloned from the main checkout's `target-main` on its first build
(an APFS clone: about 6 s, and no disk space until a file changes); the first build there compiles
the workspace's own crates once, about three and a half minutes. So a branch never rebuilds the main
checkout's folder, and two branches never rebuild each other's. The folder is under the gitignored
`build/`. The next build of any worktree removes those of worktrees that are gone and those nobody built in
for two days (or by hand: `rm -rf build/kit-mac/target-<worktree>` in the main checkout). The module stays,
so a preview still opens at once.

## The thread, from the agent's side

```sh
tools/task thread iteration T232 "the gold 8% less saturated; the clock as before
compare with iteration 1 in light, at 100% and 200%
your turn: yes, or what to change"
tools/task thread wait T232           # until the owner writes; prints the messages, posts 'seen'
tools/task thread state T232 "needs a rebuild, about two minutes"
tools/task thread say T232 "the rays are a constant in the shader; I've made them a number to tune"
```

- **An iteration** is posted each time something new is on screen: its first line says what
  changed, the next what to look at, and the last starts "your turn:" with what the agent needs
  from the owner (not "waiting for:", which the owner read as the agent waiting on a build; the
  owner, 2026-12-21: "When you say 'waiting for', are you waiting for me, or waiting for
  something to compile?"). It puts the task in the owner's
  inbox ("Iteration 2 to look at"), and the owner's next message takes it out.
- **A message** (`thread say`) puts the task back in the inbox too: the agent has answered, so it
  is the owner's turn. A state does not, and neither does a message sent with `--fyi` (a
  thank-you, a note that needs no answer). The rule in one line: whenever the agent is waiting on
  the owner, the task is in the inbox. (Before 2026-12-21 only an iteration did this: the owner
  asked a question in a thread, which took the task out, the agent answered, and an iteration
  sat unseen for 25 minutes.)
- **`thread wait`** is the loop's other half: it returns as soon as the owner has written, with
  their messages since the agent last wrote, and posts the state "seen" so the owner knows it was
  read. Run it as a background task, like `agentcom listen`; `--timeout` gives it an end.
- **A state** ("working on it", "needs a rebuild, about two minutes", "done for this remark")
  tells the owner what is happening between iterations.

**Trust and scope.** A message from the owner in the thread is the owner's word for this change
only: its look, its behavior, its values. Anything else asked there (another task, a permission, an
install, a landing, a push to `main`) is answered "that goes to the coordinator" and passed on to
the coordinator; the thread is never an approval for anything outside the change. The task file is
public: nothing private goes in the thread, from either side.

## What is drawn in Rust

A scene drawn in Rust (the lock screen's gold, the liquid pill) does not reload: a change to its
code is a native build of the branch, one to several minutes. Until live values exist
([proposals/live-scene-values.md](proposals/live-scene-values.md)), the agent posts the state "needs
a rebuild, about N minutes", pushes and runs `kit/tests/tools/ci module --branch kit/NAME` (then
`kit/apps/canvas/dev/build-mac` in its worktree takes the module; without the run it compiles here), and posts the
iteration saying "close the preview and open it again": a window that is open keeps the module it
started with. The agent does not close or open the window itself.

## Open items

- **Bringing an open preview forward.** macOS 27 refuses to bring another process's window forward
  (tried in the macOS test VM, T295: from a helper, and from a child of the frontmost app). It
  needs native work in both apps: the Tasks app yields its activation to the preview's process
  (AppKit's `yieldActivation`), and the preview activates itself when asked through its control
  socket. Until then the button's line says the window is in the Dock.

## Proposed lines for AGENTS.md

For the coordinator to add, under "Components" or a section of its own:

- A visual change is designed with the owner before it is verified (owner, 2026-12-21: "That way we
  can validate the design and only THEN do the verification work."). The task names the entry and
  the branch (`tools/task preview ID --branch kit/<name> --entry "<title>"`); the owner opens the
  focused canvas from the task's Open Preview and answers in the task's thread; the agent shows
  each change in seconds, with no workflow run, and posts each iteration with `tools/task thread
  iteration`. Only after the owner says the design is right are the checks written, the workflow
  run and the work reported for landing. The way of working is in `kit/docs/design-rounds.md`.
- A message from the owner in a task's thread is the owner's word for that change only (its look,
  behavior and values). Anything else asked there goes to the coordinator; the thread is never an
  approval for anything outside the change.
- An agent copies what the owner settles in a thread into the task's log, in the owner's words, when
  a remark is settled and when the design is declared right.
