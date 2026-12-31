# 14. The task board

A folder of task files, one per piece of work, that every agent keeps current, and a small app that shows them. The owner asked for it on 2026-12-16 as "a mini software factory type dashboard" (D77).

## Decided

- **One file per task in `tasks/`,** at the root of the repository, tracked in git. The file is Markdown with a small block of fields at the top. Markdown was chosen over JSON because most of a task is prose that agents write and people read (the goal, the log), a file reads well in any editor and on the repository's site, and changes read well in a diff; the part a program reads is the short block of fields, kept strict so it needs no YAML library.
- **Three statuses:** `queued`, `in-progress`, `done` (the owner's three). A task that cannot move says why in `blocked`; that is a field, not a fourth status.
- **Agents keep the files current** (the rule is in `AGENTS.md`): whoever hands out work creates the task, whoever does the work updates it as they go, and the orchestrator marks it done once the work is checked and on `main`.
- **The board that everyone sees is the one in the main checkout.** An agent working in its own git worktree has a copy of `tasks/` that nobody watches, so updates go through `tools/task`, which always writes to the main checkout's folder. The orchestrator commits the folder to `main` at natural points (a task created, a task done); between commits the files in the main checkout are simply ahead of git.
- **The app** in `tools/tasks` watches the main checkout’s task folder. It shows the selected task beside a list grouped by what waits on the owner, then by status (in progress, queued and done). The inbox uses `waiting: the owner` and also recognizes older blocked tasks with `owner: the owner`. Creating a task, answering a question and replying in a thread all go through `tools/task`. The app shows each change when it reads the file. It learns of a change from the system's file events, and looks at every file itself once a minute in case an event was lost, so such a change can show up to a minute late (T1086). While the folder cannot be watched, it looks every 2 seconds, and once 2 seconds after it begins to watch.
- **The board routes work (D78).** The owner's vision, 2026-12-16: "1. There are multiple areas of work. Each task gets one so that they're routed to the right agent. These can be OS, Kit, Apps, etc. 2. When I create a new task, a coordinator agent for that area of work is notified and picks it up to have an actual agent work on it. 3. When a task is blocked on me, it goes to my "inbox". I can make choices and reply to unblock there." How each part works is in "Areas, coordinators and the inbox" below.
- **Reports (owner, 2026-12-21):** "Let's add a new section to the tasks app: Reports. We'll add to the coordinators responsibilities that at the end of each day they should write a report in a report folder, again in .md about the progress made during that day." Each coordinator writes one Markdown file a day for its area in `reports/` at the root of the repository, tracked in git like the task files; the form is in [reports/README.md](../reports/README.md). The app's Reports section (T447) is a row under All Tasks. Its list holds the days that have a report, newest first, each written as a person reads it ("Monday, December 21") over the areas that wrote one. The selected day shows one area's report at a time, under a segmented control of the board's areas in their order, with the coordinator at the row's end. The area picked stays when another day is selected, and an area that wrote none that day says so. A report is drawn as a task's text is; a task id on the board is a link that opens the task in All Tasks, and a decision id is plain text. A report whose fields are missing or do not match its folder and file name is shown as written, with a quiet note of what is wrong. The app reads `reports/` beside `tasks/` (`REPORTS_DIR` overrides), before the first frame, and watches it as it watches the task folder. In Reports the toolbar's filter and search are drawn disabled.
- The usual limits for a public repository apply to task files: no secrets, personal details or local machine paths. People are named by role ("the owner", "the components agent").

## The file

`tasks/T<number>-<short-slug>.md`, for example `tasks/T012-scroll-bar-insets.md`. Numbers have at least three digits (`T001`), are given out by `tools/task new` as the highest in the folder plus one, and are not reused.

```markdown
---
id: T012
title: Scroll bar insets
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-16T22:41Z
blocked: waiting for the owner to choose between two looks
parent: T009
---

## Goal

One short paragraph: what is wanted and why, with the owner's words where there are some.

## Done when

- [x] The rule is measured on macOS.
- [ ] A check on drawn frames fails on the old behavior and passes on the new.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T21:05Z started: measuring in the test VM.
- 2026-12-16T22:41Z blocked: two looks built, waiting for the owner.

## Result

Filled in when done: what was built, where it is (commit, canvas entry), what was not verified.
```

The fields, each on one line as `key: value`, with no quoting, nesting or lists:

| Field | Required | Value |
| --- | --- | --- |
| `id` | yes | `T` and a number, the same as in the file's name |
| `title` | yes | A few words, sentence case |
| `status` | yes | `queued`, `in-progress` or `done` |
| `owner` | yes | Who is doing it, by role: `kit coordinator`, `components agent`; `unassigned` until a coordinator has given it to someone |
| `area` | yes | An area from `tasks/areas.md` (`os`, `kit`, `apps`, `mac`) |
| `created` | yes | The date, `YYYY-MM-DD` |
| `updated` | yes | The time of the last change, UTC, `YYYY-MM-DDTHH:MMZ`; `tools/task` sets it |
| `blocked` | no | Why it cannot move, in a few words; removed when it can |
| `waiting` | no | `the owner`, while the task waits for the owner's answer in the inbox; removed by the answer |
| `parent` | no | The id of the task this one is part of |
| `preview` | no | What the app's button opens for a design round: `canvas <branch>: <entry title>[; <entry title>...]`, `web <branch>: <route>` or `page <short name>` (see "Previews and the thread") |
| `priority` | no | `high`, for a task on the critical path, listed first; absent when normal, and no other value. It is the last field of the block. Set and cleared only by the lead coordinator (see "Priority") |

The body's sections are `## Goal`, `## Done when` (a checklist), `## Log` (one dated entry per event, newest last; `tools/task` appends them) and `## Result`. `Goal` is required; the others are added when there is something to put in them. A reader must accept a file with a missing optional section, and show a file whose fields it cannot read as a broken task rather than hide it.

**How a task's text is written** (owner, 2026-12-21: "I see some tasks that have big blobs of text with no new lines. Can you update them so that they're more readable?", and the same day: "I just need more newlines in the .md files."). A goal, a question and a result are written in short paragraphs and lists, never as one block: one or two sentences a paragraph, about 200 characters at most; the owner's words as their own paragraph, with who said them and when (a long quote split at its sentences); what is known, what is to be done (a list when it is one: "three steps", "to do") and what is left out, each apart. In a goal or a result a paragraph is separated by an empty line (a single newline is joined into the paragraph by the app). In a question each line is shown as its own line, an empty line between points; no line of a question may read as an option (`1. ...`), a `Lean:` or a heading, and a dash at the start of a line is shown as a dash. A log entry or a `Done when` item that is longer than a sentence or two goes on over several lines: its first line as always (`- <time> text`, `- [ ] text`), then each further sentence as an item indented under it (`  - text`), which the app draws as a list under the entry; every reader of the first line (the last log line, the items `check` counts, the inbox's time) is unchanged. An `Answer` line stays one line: the app reads any other line in that section as a broken choice.

A task that waits on the owner's choice has two more sections, after `Goal`:

```markdown
## Choice

How tall is a sidebar row?

1. 24 pt
2. 28 pt
3. 32 pt

Lean: 2

## Answer

- 2026-12-17T09:12Z option 2: 28 pt
- 2026-12-17T09:20Z wrote: 28 pt, and check it against the toolbar at 2x
```

A task in a design round may also have a `## Thread` section, after `Answer` (below, "Previews and the thread").

`Choice` is the question, then the options as a numbered list counted from 1 (at least two), then an optional `Lean: N` naming the option the asker leans to. An open question is the question alone, with no list and no `Lean`. `Answer` has one line per answer, either `option N: <the option's text>` (with `; note` after it when the owner added one) or `wrote: <text>`, newest last: the last line is the answer and the earlier ones stay as history. The order of sections is Goal, Choice, Answer, Thread, Done when, Log, Result. The app shows the lean as "(Recommended)" and never preselects it.

## Priority

The owner asked on 2026-12-27 for a flag that puts critical-path tasks at the top of the Tasks app, so that the owner can unblock them first (T2285).

- **Only the lead coordinator sets or clears it:** `tools/task priority ID --by lead-coordinator`, and with `--clear`. Without `--by lead-coordinator` it is refused; as with `done --by coordinator`, this is a guard against habit, not against a forged name. Another coordinator asks the lead coordinator over agentcom.
- A change writes one log entry, `priority: high` or `priority: cleared`, and `updated`. Setting what is set, or clearing what is not, says so and writes nothing.
- `inbox` (and `list --waiting`) and `list` put priority tasks first, each part in its usual order (`inbox`: oldest question first; `list`: by number), and mark them `(priority)` before the title. `inbox --json` has `priority`: `"high"` or `null`.
- A done task keeps the field as history and is listed with the others.
- The flag's log entry is not work on the task: it does not reset `quiet`, and it does not count as the coordinator having seen an owner's answer.
- A copy of `tools/task` or of the app from before the field keeps it when it writes a task and ignores it when it reads one. That older `validate` alone reports it, as an unknown field.

## Previews and the thread

Proposed in T295 (not yet a decision): the way a visual change is designed with the owner in a loop of seconds before it is checked and landed (owner, 2026-12-21: "I want the ability to have an agent work on something, see the result maybe in a new window through HMR, and have changes land in a matter of seconds, without needing CI/main/merge/etc."; "That way we can validate the design and only THEN do the verification work."). The way of working is in `kit/docs/design-rounds.md`.

**The preview** is what the button in the task's details opens. It is a target of a known kind, never a command: a task file can be written by any agent and is public, so pressing a button never runs a string a file holds. The app maps each kind to one fixed action with checked arguments (`tools/tasks/src/preview.ts`):

| Kind | In the task file | What the button does |
| --- | --- | --- |
| `canvas` | `preview: canvas kit/t232-scene: Lock screen; Liquid pill`: a branch and one or more entry titles (or `Group/Title`) | "Open Preview": the focused canvas (`kit/apps/canvas/dev/preview-mac --task ID`), a window of its own run from the branch's worktree on this machine, showing only those entries, with hot reload and the thread at its right. While it is open, pressing again does not yet bring it forward (macOS refuses that from another process). |
| `web` | `preview: web branding/t1645-home: /`: a branch and a route. The route begins with one `/`, then letters, digits and `. _ ~ / -` only; no `..`, no `//`, no query, no fragment | "Open Preview": the website of the branch (`web/dev/preview-mac --task ID`), its state read from `build/preview/<ID>/status.json` with the canvas preview's fields and rules. Where the program is not there, the button says that it could not open. |
| `page` | `preview: page App icons: the first set`: a short name | "Open Page": a page whose `url` is on claude.ai opens in the default browser (`open` with the address), since a private page there needs the person's sign-in; any other page opens in the window a website's preview has (`web/dev/preview-mac --task ID`), with the thread at its right, its state read as a website's is (the status file's `branch` is `@page`). Neither the address nor a project's folder is in the task file, since a private one must not be published: both are kept in `build/preview/targets.json` of the main checkout (gitignored), by task id, as an https `url` or a `devServer` (`cwd`, an absolute folder of a project that has Vite installed, and `route`, `/` when left out). A `devServer` wins; the preview runs it and ends it with the window. On a machine with neither, the button is disabled and says so. |

`tools/task preview ID --branch kit/<name> --entry "<title>" [--entry ...]`, `tools/task preview ID --branch <branch> --route /<path>`, `tools/task preview ID --page "<name>" --url https://…`, `tools/task preview ID --page "<name>" --dev-server FOLDER [--route /<path>]` and `tools/task preview ID --clear` set and remove it, with a log line (the page's name, never its address). `--page` replaces the task's whole entry, with a `url` or a `devServer`; `--dev-server` refuses a folder that is absent, has no `package.json` or has no Vite installed.

**The thread** is the back and forth of one design round, in the task's `## Thread` section: the owner writes, the agent answers, about that change only. One entry a line, newest last, further lines as items under it, as in the Log:

```markdown
## Thread

- 2026-12-21T05:10Z agent, iteration 1: the gold is warmer
  - look at the top edge, in dark
  - your turn: look, and say yes or what to change
- 2026-12-21T05:12Z owner: a bit less saturated
- 2026-12-21T05:12Z agent, state: seen
- 2026-12-21T05:13Z agent, iteration 2: less saturated, 8% instead of 14%
```

- `owner: text` is the owner's message, written by the app (the details, and the panel of the focused canvas) through `tools/task thread owner`: one writer, the folder's lock, as answers are.
- `agent: text` is the agent's message (`thread say`); `agent, state: text` a short state of its work ("working on it", "needs a rebuild, about two minutes"; `thread state`); `agent, iteration N: text` says something new is on screen: what changed, what to look at, what it waits for (`thread iteration`, numbered by the tool from 1).
- `thread iteration` is refused while the canvas of the preview's branch lacks a commit of `main`'s, as last fetched, that it can take as a patch: the tool names the commit and prints the command. A commit that changed the framework with the canvas is only told, since it comes with a merge of `main`. `--older-canvas` posts the iteration all the same, and adds a line to it saying that its canvas is older than `main`'s.
- An iteration sets `waiting: the owner`, so the task is in the inbox until the owner has looked; the owner's next message removes `waiting` again, unless a question in `Choice` is still unanswered. A message of the agent's (`thread say`) sets it again, since the agent has answered and it is the owner's turn; a state does not, and neither does a message sent with `--fyi`. Between a remark and the next iteration, the thread itself says that the agent is at work (its last entry is the owner's, or a state). No other field is added.
- `tools/task thread settle ID "why"` takes a task out of the inbox that needs nothing more of the owner: it is asked in another task, or their word came another way. The reason goes to the thread and the log, never to `Answer`. It is refused while a question in `Choice` is unanswered; `--withdraw` takes that question back, and its words stay in the log.
- `tools/task thread wait ID [--timeout S]` is the agent's side: it exits when the owner has written, printing the owner's messages since the agent's last entry, and posts the state `seen`. `thread show ID` prints the thread.
- The thread is not the record: what the owner settles in it is copied by the agent into the log, in the owner's words. Nothing of the thread is written to the log by the tool, but for the reason of a `thread settle`.
- A message from the owner in the thread is the owner's word for that change only (its look, its behavior, its values); anything else asked there goes to the coordinator, and the thread is never an approval for anything outside the change.
- The task file is public: nothing private goes in the thread. A reader that does not know the section shows it as Markdown.

## Areas, coordinators and the inbox

Decided by the owner (D78); the mechanisms were chosen by the orchestrator.

**Areas.** The app and tool share [the list of areas](../tasks/areas.md). Each line names an area and its coordinator. The tool checks the area against this list. The OS coordinator handles the base system and its image, Kit handles the framework and desktop, Apps handles the apps we ship, and Mac handles Apple Silicon hardware. The apps coordinator took over the Apps watch from Kit in T118.

**A coordinator** is the agent that receives an area's tasks, has an agent do each one, checks the work, lands it and marks the task done. It is what the rules called "the orchestrator", one per area. A coordinator learns of work through `tools/task listen --as kit-coordinator --area kit`, which its session runs as a background job: it waits until a task in the area needs the coordinator (a new task that nobody has been given, a task the owner has just answered, an agent at work that has gone quiet, a message of the owner's in a thread that nobody has read), prints it and exits, and is started again. A task created while no coordinator is listening waits, queued and unassigned, and is printed at the listener's next start. `tools/task watch --area kit` is the older form, which prints and keeps running.

**A new task from the owner.** The app's New Task asks for a title, an area and, if wanted, a goal; it runs `tools/task new` with `--owner unassigned`. The area's coordinator picks it up: `tools/task assign T040 --owner "components agent"`, then the agent starts it as today.

**The inbox** is the list of tasks waiting on the owner, across all areas. An agent or a coordinator puts a task there with a question: `tools/task ask T040 "question" [--option "..." ...] [--lean N]`. That writes the question in the task (the `## Choice` section; with no options it is an open question; a question may have several lines and paragraphs, which the tool keeps and the app shows as written, as long as no line reads as an option, a `Lean:` or a heading), sets `waiting: the owner` and leaves `owner` as it is, so the answer goes back to whoever asked. The owner answers in the app, by picking an option, by writing, or both; the app runs `tools/task answer`, which records the answer, removes `waiting` and `blocked`, and the area's watch prints the task for its coordinator.

**The app** has a sidebar: Inbox, with the number waiting; All Tasks; then one row per area. Beside it, the selected list, grouped as before (in progress, queued, done), and the selected task's details. New Task is in the toolbar.

Not decided: starting a coordinator when none is running (see Open).

## The tool

`tools/task`, run from anywhere in the repository or one of its worktrees:

```
tools/task new "Scroll bar insets" --owner "scrolling agent" --area kit [--parent T009] [--status queued]
tools/task start T012 [--owner "..."]            # status in-progress, a log line
tools/task log T012 "measured on macOS: ..."     # a log entry, updated; text of several lines: the first, then the others under it
tools/task block T012 "waiting for the owner"    # sets blocked, a log line
tools/task unblock T012
tools/task check T012 2                          # ticks the second item of "Done when"
tools/task done T012 "what was built, where"     # status done, clears blocked, writes Result (its lines and paragraphs kept)
tools/task assign T012 --owner "scrolling agent" # gives an unassigned task to an agent, a log line
tools/task priority T012 [--clear] --by lead-coordinator   # critical path, listed first; the lead coordinator only
tools/task ask T026 "How tall is a sidebar row?" [--option "24 pt" --option "28 pt"] [--lean 2]
                                                 # writes Choice; waiting: the owner, blocked on the answer
                                                 # (choose is the same command)
tools/task ask T026 "..." [--option ...] --reword # writes an unanswered question again (wording, lines, options)
tools/task answer T026 (--option 2 | --text "..." | --option 2 --text "note")
                                                 # appends to Answer; removes waiting and blocked
tools/task reflow T012 --section Goal < text     # lays a Goal, Result, Choice's question, Log or Done when out again;
                                                 # refused unless the words are the same, in the same order
tools/task reword T012 --title "Scroll bar: insets at both ends"   # new words; the old ones go into the log
tools/task reword T012 --goal - < text           # the whole goal, from standard input (or --goal "...")
tools/task reword T012 --item 2 "A check on drawn frames fails before and passes after."   # an open item, as `check` counts
tools/task preview T295 --branch kit/t232-scene --entry "Lock screen"   # or --page NAME --url https://…, or --clear
tools/task thread say|state|iteration T295 "text"   # the agent's side of the design round's thread
tools/task thread settle T295 "why" [--withdraw]    # nothing more is needed of the owner: out of the inbox
tools/task thread wait T295 [--timeout S]           # waits for the owner's message, prints it
tools/task thread show T295
tools/task listen --as NAME [--area A ...] [--task ID[:MIN] ...] [--quiet-after MIN] [--unread-after MIN]
                 [--timeout S] [--json]          # waits until something needs NAME, prints it, exits
tools/task listen --who                          # the listeners: what each listens to, alive or not
tools/task inbox [--area A ...] [--json]         # what waits on the owner, oldest first
tools/task day [--area A ...] [--date YYYY-MM-DD] [--json]   # the facts of a local day for a report: tasks created and done, log entries by task, the owner's answers and thread messages, what waits on the owner
tools/task status [--area A ...] [--owner NAME] [--stale] [--json]
                                                 # the tasks in progress: owner, items, last entry, turn
tools/task watch --area kit [--once]             # a line per task that needs the area's coordinator
tools/task list [--status in-progress] [--waiting]
tools/task show T012                             # the file as it is
tools/task path [T012]                           # the folder it writes to, or a task's file
tools/task validate                              # every file in the folder against this spec
```

`new` takes the goal from `--goal` or standard input and `--done-when "item"` any number of times. It requires a goal, except for a task created with `--owner unassigned` (the owner's New Task in the app): its Goal section may be empty until its coordinator writes it, and `validate` accepts an empty goal only while the owner is `unassigned`. A write that fails prints one plain line with the file's name ("cannot write T017-….md: permission denied"), no path and no traceback; `start` and `unblock` take `--note`; `done` is refused without `--by coordinator` (`--by orchestrator` is accepted too; a guard against habit, since only an area's coordinator marks a task done). `--dir PATH` or `TASKS_DIR` points it at another folder, for tests and fixtures. Its tests: `python3 tools/task_test.py`.

`ask` leaves `owner` as it is and logs `asked: <question>` with its options; with no options it is an open question, answered only in writing. It is refused on a done task and while the task's question is unanswered. Asked again after an answer, it replaces `Choice` and `Answer` with the new question: the earlier question and its answer stay in the log. `answer` leaves the status and the owner as they are and logs `answered: ...`, so the task leaves the inbox at once with its answer in the details; it is refused on a done task and on a task with no valid question. `validate` checks `Choice` and `Answer` too.

`watch` prints `T040 new <title>` for a task of the area whose owner is `unassigned`, and `T041 answered <title>` for one whose last log line is an `answered:` line. Any later log line (an `assigned`, a `started`, a note) ends that, which is how a coordinator acknowledges an answer. It prints a task once each time it newly needs the coordinator, never a repeat, and prints the current ones when it starts. While nothing changes it costs one stat of the folder a second, plus one for each file that could not be read; it never stops on a file caught half written. `tools/task` replaces a file by renaming, which changes the folder, so its own writes are never missed; an editor that saves a file in place is seen only when the folder next changes.

`reflow` takes the new text of one section on standard input and refuses it unless it holds the same words in the same order as the old: it lays a text out, it cannot change it. A goal or a result may gain bullets (`- `) and lose them, paragraph breaks and line breaks; a line may not newly start with anything else the app would draw as Markdown (a heading, a numbered item, a code fence, a rule), and a paragraph or an item may not split inline code or bold. A question gains or loses only line and paragraph breaks; its options and its `Lean:` line stay byte for byte. A Log or a `Done when` is laid out entry by entry: each entry keeps its time or its check mark, its place and its words, and entries written since the text was read are kept. A reflow changes no fact: it writes no log line and leaves `updated` as it is, so the order of the lists does not move. `done` keeps a result's lines and paragraphs, as `ask` keeps a question's; a result added under an earlier one is a paragraph of its own.

`reword` writes one part of a task in new words, so that a goal which is no longer true does not stay on the board: the title, the whole goal, or one open item of `Done when` with the lines under it. The old words go into the log (`reworded the goal; it was: ...`), so nothing that was written is lost, and `updated` is set. The file keeps its name when the title changes. The same words again change nothing.

It is refused, and the file left as it is:

- on a task that is done, and on a ticked item: their words are the record of what was done and checked;
- when it would change the owner's words. A quote counts as the owner's when a date or the word "owner" stands beside it in its paragraph; for a quote that starts its paragraph, the paragraph before counts too. Each one must be in the new text word for word, still in quotes and still with a date or the owner beside it. It may be laid out again, and everything around it may change.

It cannot know the owner's words when they are not in quotes, as in a goal typed in the app's New Task. Put such a goal in quotes, with who said it and when, in the new text.

`list --waiting` is the inbox as text, oldest question first.

### The listener and the read commands

Asked by the owner on 2026-12-21 (T366), after the coordinator's watch, piped through a filter, could not wake it: "Can we build a sort of local util, just like agentcom, that agents can use to interact with tasks without needing to grep/use their own commands?" So nobody builds a pipeline around the board: a coordinator or an agent runs one command, and reads with three.

**`listen`** works as `agentcom listen` does. It is run as a background task; it blocks, and exits 0 once it has printed what needs its caller, at once if something is already pending. The caller reads what it printed and starts it again. Each event is one line, written and flushed at once, the task's id first:

```
T040 new: <title> (unassigned, nobody has it yet)
T041 answered: <title>: option 2: 28 pt; and check it at 2x
T106 quiet: <title>: compositor agent, no entry for 2h05m (last 2026-12-21T21:36Z)
T310 unread: <title>: the owner wrote in the thread 14m ago and no agent entry has followed
T295 thread: owner: a bit less saturated
  and the clock lower
T366 done: <title>
T055 waited: <title>: T044 done; still not done: T046
waited: 2 open task(s) wait only for closed ones: T010 T011
```

- `--area A` (repeatable) is a coordinator's. It is told of `new` (a task of the area whose owner is `unassigned`), `answered` (the owner's answer, printed whole), `quiet` and `unread`.
- `quiet` is a task in progress with an agent at work and no log entry, nor agent entry in its thread, for `--quiet-after` minutes (100 by default, the rule in `AGENTS.md`; 0 turns it off). Left out: a task that is blocked, waiting on the owner, unassigned, held by a coordinator (an owner with "coordinator" in it), or silent for two days or more (that one is `abandoned` in `status`). It is told once a spell: a new entry starts the next one.
- `unread` is an owner's message in a thread that no agent entry has followed in `--unread-after` minutes (10 by default), not even the `seen` that `thread wait` posts: the round's agent is not listening.
- `--task ID` (repeatable) is an agent's, on its own task. It is told of `answered`, `thread` (each of the owner's thread messages, further lines indented) and `done`. A task named this way is also `quiet` whatever its owner, after `--quiet-after` or its own limit (`--task T363:140`), so that a coordinator can name the tasks it started under its own name.
- `waited` (with `--area` or `--task`) is an open task whose `blocked` line names, by id, a task that has become done: what is done, then what it names that is still not (or `nothing else it names is open`). One line a task, once. Only ids in that line count (`T044`, not a branch's `t1007`); nothing is guessed from words, and no field is added to the files. A name's first look says instead, in one line without an id, which open tasks in its scope wait only for closed ones (as `status` judges it), and after that says nothing of what was closed before. With `--json`, `kind` is `waited`; that one line has an empty `id` and the list in `ids`. A listener of named tasks also reads the files of the tasks they name.
- The listener never writes a task file. A design round's agent keeps `thread wait`, which posts `seen`. The coordinator's word to an agent is not on the board: it goes by agentcom, so an agent keeps `agentcom listen` running too.
- `--timeout S` gives up after S seconds: exit 0, nothing on standard output, one line on standard error. `--timeout 0` only checks. `--json` prints one object a line per event: `id`, `kind`, `title`, `area`, `owner`, `at`, `text`.

What a name has been told is kept in `build/task-listen/<name>.json` of the checkout whose `tasks/` folder this is: gitignored, nothing in a task file. Per task it holds the marks of what was told: the last answer, the number of the owner's thread messages, the quiet spell, the unread message, and whether `new` and `done` were told. Beside them it holds the numbers of the tasks the name has seen done (`closed`, or `closed_named` for a listener of named tasks only), which `waited` is judged by.

- Each pass compares the files with that record, prints the differences, then saves it. So an event that came while nobody listened is printed at the next run, once. An answer is told even if a log line came after it, which `watch` would have missed.
- The record never goes back, though the files can: a `git pull --rebase` in the main checkout puts them back to the pushed state for a moment (it checks out `origin/main`, then picks the local commit). On 2026-12-22 a listener that read them then told an answer twice and an old answer after a new question. So each thing told is kept by what identifies it in the file: an answer by its line (time and text), a spell without an owner by its `assigned: unassigned` entry, a task's being done once. The rest are marks that only move forward: the number of the owner's thread messages told, the latest sign of work and the latest agent entry ever read (quiet and unread are measured from them).
- A task a name has never seen follows `watch`'s rule: told if it is unassigned, or if its last log line is the owner's answer; the rest is taken as already told. A name's first run says on standard error how many tasks it took so, and how many it reported.
- Two names have two files and share nothing. A second listener under the same name replaces the first, which exits 1 saying so (agentcom's rule); `--timeout 0` replaces nothing.
- `tools/task new ... --as NAME`, or with `TASK_AS=NAME` in the environment, records the new task as told for NAME, so a coordinator's own listener is not told of the tasks it queued itself. Without it the task is reported as new to the area's listeners, which is right for a task someone else created. The Tasks app's New Task passes no name, so the owner's tasks always reach the coordinator. `TASK_AS` is also `listen`'s default for `--as`.
- `listen --who` prints each name, what it listens to, and whether it is listening (with its process), exited (when, and why: told events, timed out, stopped) or dead (its process is gone without a word). It is the coordinator's check that its listener runs.
- A file caught half written keeps its last good reading and is read again a second later, as in `watch`. While nothing changes a listener costs one stat of the folder a second, and a pass over the tasks it holds in memory every 15 seconds for the clock (`quiet`, `unread`); a pass over the whole board, started fresh, takes about a quarter of a second.

**`inbox`** is what waits on the owner, priority tasks first and then oldest first (`list --waiting` prints the same): `T026  kit  2026-12-21T09:02Z  Sidebar rows: How tall is a sidebar row?`. `--json` gives `id`, `area`, `title`, `owner`, `since`, `question`, `options`, `lean`, `round` (whether the task has a thread), `priority`.

**`status`** is the tasks in progress, one a line: `T021  kit agent  items 1/2  last entry 2h10m ago  quiet; only the last item open  Last open`. Its flags are:

- `blocked: <why>`.
- `owner's turn` (in the inbox), or `agent's turn` (a design round that is not).
- `quiet` (as above).
- `abandoned`: no entry for two days.
- `all checked`: every `Done when` item ticked, still in progress.
- `only the last item open`: the agent's part is done and the coordinator's is left.

`--stale` keeps the tasks that are quiet, abandoned, all checked or have only the last item open. `--owner NAME` keeps one owner's. `--json` gives each task's `id`, `title`, `area`, `owner`, `status`, `blocked`, `waiting`, `turn`, `last_entry` (`at`, `text`), `last_activity`, `minutes_since`, `items` (`checked`, `total`, `open`) and `flags`.

After those, under `their reason to wait is gone:`, `status` lists the open tasks, queued ones too, whose `blocked` line names only tasks that are done: id, owner, status, `waited for T044`, title. Naming itself does not count, and a task that names no other task, or only its parent, is left out. `--area` and `--owner` narrow it; `--stale` does not. `--json` is as before, without this list.

`watch` stays as it is while the coordinators move to `listen`.

Until `tasks/areas.md` exists in a folder, any well-formed area is accepted there (fixtures and tests have none).

It finds the main checkout (the first entry of `git worktree list`), writes there, gives out the next number without two agents ever getting the same one, and replaces a file in one step so that a watcher never reads half of it.

## Open

- Starting agents from the coordinator itself. Today an answer or a new task reaches a coordinator only while its session runs a watch, and the coordinator passes it on by hand. The owner's direction (2026-12-16): "I think at some point we'll want to run Claude directly from the coordinator, so that messages can properly be delivered to the right place. But that's okay for now." Not built; how the coordinator runs agents on the owner's machine, and what that costs, is the owner's call when the time comes.
- Whether the board should later hold more than this repository's work (the agent manager of the vision is the long-term home for watching agents; this board is a first, small step toward it and a real app to exercise the framework).
- Whether the app should also support editing a task or dragging it between statuses.
