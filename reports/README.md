# Reports

One report a day from each coordinator, about the progress made in its area that day (owner,
2026-12-21: "at the end of each day they should write a report in a report folder, again in .md
about the progress made during that day."). The Tasks app shows them in its Reports section
(task T447).

The rule is the owner's. The form below is the kit coordinator's proposal for it, and changes
when the owner or a coordinator finds it wanting.

## Where and when

- One file a day and an area: `reports/<date>/<area>.md`, for example `reports/2026-12-21/kit.md`.
  The area is one of [the board's areas](../tasks/areas.md).
- The date is the owner's calendar day, which is the date the owner's computer shows
  (`date +%F` there), not the board's time stamps, which are in UTC.
- It is written at the end of the day. A coordinator whose session was not running writes the
  missed day's report when it next starts, from the board.
- The coordinator commits it to `main` like a task file, in a commit marked `[skip ci]`.
- A report that was wrong is corrected in place, with a line under `## Corrections` saying what
  changed and when.

## The form

A report is read in the app in about two minutes. It is written as a task's text is: short
paragraphs and lists, one or two sentences a paragraph, no block of text.

```markdown
---
date: 2026-12-21
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-21

## In short

Three to five lines: what the owner can see or do today that they could not yesterday, and the
one thing that most needs their attention.

## Landed on main

- What changed for a person or for someone building on this area, with its task (T123). Say
  what was checked, and what was not.

## In progress

- What is being worked on, by which agent, and what it waits for.

## Decided

- The owner's decisions of the day, with their record (D123).
- A design choice the coordinator made itself is said to be the coordinator's.

## Waiting on the owner

- Each question in the owner's inbox from this area, oldest first, with its task.

## Problems and bottlenecks

- What went wrong or slowly, with a measurement, and what would lift it.

## Next

- What comes first tomorrow, in the plan's order.
```

A section with nothing to say is left out, except `In short`.

## What a report may claim

- It is written from the board: the day's task logs, landings and answers. Not from memory.
  `tools/task day --area <area>` prints the day's facts for an area (tasks created and done, the
  day's log entries, the owner's answers, what waits on the owner); `--date` names another day.
- "Landed" means on `main`, on a run or a look that the coordinator read itself. What is on a
  branch is "in progress".
- What was not verified is said, as in any report in this repository.
- The usual limits for a public repository apply: no secrets, personal details or local machine
  paths; people are named by role; no address of a private page.
