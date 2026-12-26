---
id: D185
title: After a rollback, the version left is never taken automatically again; it is still offered with a warning, the failure is reported, and automatic updates resume with a later version
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D416, D425]
refines: []
specs:
  - specs/08-base-build.md
---

# D185: After a rollback, the version left is never taken automatically again

After a machine goes back to its previous version, it never updates by itself to the version it left. Settings still offers that version, with a plain warning about what happened and without prompting. What went wrong is reported, with the exact version. When a later version is published, automatic updates resume, and the last version known to work is kept as the one to go back to. The owner added a further step that is not yet firm: the failure gets a signature, and the machine updates by itself only to a version that says it fixes that signature.

**Status:** decided on 2026-12-21 by the owner, answering task T265. Rules 1 and 4 are built into the update command and checked in every build since 2026-12-22, with versions in order since 2026-12-23 (below, "What is built"); Settings' side of rule 2 and the report of rule 3 are not. The error signature is recorded as the owner's direction, with its open points in [Q172](../specs/open-questions.md).

## The decision, in the owner's words

> "After a rollback: 1. Never autoupdate again to the broken version. 2. In the settings, we'll still show it as a possible update, but with a big warning about what happened (and no prompts for the user to update). 3. We'll send telemetry back about what went wrong, and the precise version. 4. When a new update becomes available, we can auto-update again, but keep the last known good version as possible rollback."

Added a few minutes later:

> "In addition to what I just answered for rollbacks: we might also want to have a unique "error signature" that we report. We then only auto-update to an image that includes that "error signature" in a sort of manifest of what it fixes. (So that we don't auto-update to a new image with the same problem)."

## Context

The system is delivered as whole images, and a machine keeps two: the one it runs and one other. Going back to the other one is a command of the updater (bootc) and a restart.

On the lab machine on 2026-12-21, after going back and restarting, an update to the same tag did nothing and said "No changes". The updater skips, on purpose, a version it already holds, as the running one, the staged one or the one to go back to (read in its source at our version). The way forward was to give the "go back" command a second time. That is correct behaviour of the tool and a dead end for a person, who would conclude that updates are broken. The owner, the same day: "there's no way we'll expose such quirks to users. Find possible solutions and I'll make a call."

## Options considered

Put to the owner by the coordinator of the base system. In all of them people never type the updater's own commands: one update command of ours decides, and Settings and the automatic updates use it.

1. The version left is set aside: automatic updates skip it and take the next one; Update shows it plainly with one button to install it again. The same when a new version fails to start and the machine falls back by itself. This was the coordinator's lean.
2. Update always moves forward: after going back, the next update puts the newest version back at once.
3. People cannot go back at all, as on macOS and iOS; the previous version is only the safety net when a new one fails to start.
4. Change the updater itself so that its update command selects a version it already holds.

The owner's answer is the first option, made more precise (no prompts, a warning, a report), and taken further by the error signature.

## Why this option

The reasons the owner gave are in the answer and in the request that led to it: a person must never meet the updater's quirks, and a machine must not be put back by itself on a version that already failed on it, nor on a later one "with the same problem". No further reason was given.

## What it means, and what is not settled

The orchestrator's reading and observations; where a point is open it is marked.

- **"Never" is about automatic updates.** A person may still install the version they left, from Settings, knowing what happened. While that version is still on the disk, installing it again downloads nothing (measured on the lab machine: instant).
- **What the updater does today agrees with rule 1 by accident.** Its skip of a version it holds is what kept the lab machine off the version it had left. It is not a stated rule, it lasts only while that version is one of the two on the disk, and it says nothing to the person. So the rule needs a record of our own, kept on the machine where it survives restarts and updates: which version was left, when, and why.
- **Rule 4 is what the two-version scheme gives when the next version arrives:** it becomes the running version, the version that worked becomes the one to go back to, and the version that was left is dropped from the disk. "Known good" needs a definition (a version that started and was used, by some mark of ours): open.
- **A machine that falls back by itself.** The decision's "rollback" covers a person choosing to go back. Whether the system also goes back by itself when a new version fails to start is planned and not built for our way of storing images (the updater has no boot counting there; [specs/21-boot-integrity.md](../specs/21-boot-integrity.md)). When it exists, these rules apply to it the same way.
- **The report (rule 3)** is the first concrete use of the reporting system that the project already decided to have ([D138](D138-telemetry-and-error-reporting.md)). What is collected, whether it is on by default or asked for, and how personal data is kept out are open there (Q129) and are not decided by this record. When a person goes back by choice and nothing failed, there may be nothing that "went wrong" to send unless they are asked.
- **The error signature** is the owner's "might", so it is a direction, not yet a rule. As stated it changes rule 4: automatic updates resume only with a version whose list of fixes includes the signature that this machine reported, not with any later version. Open (Q172): how a signature is made so that the same failure gives the same signature on every machine and carries nothing personal; what the signature is when a person went back by choice; who writes a version's list of fixes and how it is read before the version is downloaded; and what bounds the wait, since a machine whose signature no version ever claims would otherwise stay behind for good, security fixes included.

## What is built

On 2026-12-22 (task T265, the first of two stages) and 2026-12-23 (the second), in the one update command that people, the timer and later Settings use, `rouge-update`. The orchestrator chose these points while building it; none was put to the owner as a question, and each can be changed.

- **The record (Q172 a).** The version left, when, how and by whom is written to a file on the machine's own subvolume, the one place that lasts across restarts and updates and is the same for every version on the disk. A factory reset empties it. It is written whole, before the change it records, and put back if the change fails.
- **Rule 1.** The automatic form skips the version set aside, with one line in the journal. A run by hand does not install it either: it says this computer went back from it and when, and names the one command that installs it anyway.
- **Rule 2, the part that is not Settings.** That command exists (`rouge-update --again`; instant while the version is still on the disk), and `rouge-update status --json` gives a program what it needs to show the warning: the version set aside, since when, how, and whether it can be installed again or gone back to.
- **Rule 4.** A later version is taken as usual, by hand or automatically, and the version that worked becomes the way back.
- **A version stays set aside until a later one runs,** not merely until a later one is staged: between the two it is still the version kept on the disk, and going back would lead onto it. So going back is refused there, with the reason.
- **Going back made another way** (the updater's own command, or one day the machine itself) is noticed by the next run and treated the same; how it went back is then recorded as not known.
- **A record that cannot be read never stops updates.** It is kept aside and a new one started; the machine then remembers nothing set aside, and says so.
- **Versions in order (second stage, 2026-12-23).** Versions are still told apart by digest, and are put in order by the number of [D194](D194-versions-follow-the-reference-apps-scheme.md) where a rule needs an order. An image from before versions is older than every version; two such images are not ordered, and "later" between them still means "not one of these".
- **No update moves a machine to an older version.** When the name a machine follows gives a version older than the one that runs (a name moved back by its publisher, or by anyone who can write it), the automatic form stays and says so in one journal line, and a run by hand says so with both numbers and installs nothing.
- **Rule 4 by number.** A version stays set aside until a version later than it runs: later by number, no longer "any other". A version between the one gone back to and the one set aside is taken as an update, and the version set aside stays set aside. Going back from that one too sets both aside; neither is installed by itself.
- **Another build of the version set aside** (the same number under another digest: the same commit built again) is treated as the version set aside.
- **An order holds within the name the machine follows, and not across names.** This is the orchestrator's ruling, not the owner's word. A person who names another line of images by hand (`rouge-update --to` with another name) has made a deliberate choice, and the numbers of two lines need not compare: a work branch counts its own commits. So such a run is not refused by number. Everything that goes by digest still applies to it, and it says in one sentence, before it takes the image, when that image is older than the one that runs. The automatic form, a plain run and `--to` the name already followed never take an older version.
- **Status says what is true in each state:** what the next restart changes after `back` or `--again`, and every version set aside.

Checked in every build by seven tests in a virtual machine (an update, back, then each path a person can take; a later version published; the updater's own rollback noticed; versions in order: an older one refused automatically and by hand, a later one taken, another name taken when named), and the first stage was read by two outside harnesses before it merged. The second stage changes no privilege and no interface that another process reaches, and was read by the orchestrator alone. Not built: Settings' warning (the apps' work), the report (rule 3, waits on Q129), the error signature (Q172 b), and "known good" beyond "the version this machine went back to".

## What it costs

- One update command of ours, used by people, Settings and the timer, with its own small state on the machine. People are never shown the updater's commands (the install guide already names none for this).
- A warning and an "install anyway" in Settings: the desktop's work, on an interface the base system provides.
- The signature needs the reporting system, a place where reports become entries in a version's list of fixes, and that list carried with each image. None of it exists.
- A machine that went back stays one version behind until a later version arrives (or, with the signature, until one claims the fix).

## Links

- Updates and what a person sees: [specs/08-base-build.md](../specs/08-base-build.md), section 10.
- Reporting: [D138](D138-telemetry-and-error-reporting.md), tracker Q129.
- Open: tracker Q172. Board task T265.
