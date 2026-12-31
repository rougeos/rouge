---
id: D225
title: An app may outlive its last window, and a launch reaches the running app; any other app ends with its last window unless it shows a status icon
status: decided
date: 2026-12-22
decided_by: owner on the coordinator's proposal
supersedes: []
superseded_by: []
refined_by: [D484, D485]
refines: [D85, D173]
specs:
  - kit/docs/proposals/app-lifetime.md
  - specs/13-app-framework.md
  - specs/kit-plan.md
---

# D225: An app may outlive its last window

An app of the framework can declare that it runs without a window. Its process then stays when its last window closes, and a later launch reaches that process instead of starting another. An app that does not declare it ends when its last window closes, as today, unless it shows a status icon (D173). Files is the first app that stays.

**Status:** decided on 2026-12-22 by the owner, answering task T486.

## Context

The owner asked that a Files window always opens at once, also when no Files window is on screen (2026-12-17: "This should also be the case when no Files window are visible, so that opening a window is always INSTANT."), and exempted our own system apps from the rule that nothing runs unseen (D85's refinement: "especially the Files app, as its such a core part of the DE").

The framework had one window per process. Closing the last window ended the process, and a second launch was a second process. So Files could keep nothing between two windows: every window was a cold start with an empty cache.

The design is `kit/docs/proposals/app-lifetime.md` (task T486). What it measured, in a container on a development machine, drawing on the CPU:

- a kept process with no window and no cache holds 35.5 MB of private memory when started with two allocator arenas (88 MB without that setting); a bare helper process holds 17.0 MB; a cache of 10,000 folder entries adds about 18 MB to either;
- a window reopened in the kept process draws its first frame in 1.3 to 5.9 ms;
- a cold start takes 63 ms there, and about 0.8 s for a first start on the image in a virtual machine.

Nothing was measured on a GPU or with Files itself; the design says so.

## Options considered

For where the state lives while no window is open:

- the whole process stays (its JavaScript, its renderer and its cache), with the window's drawing parts released;
- the whole process stays with its window kept hidden;
- a small helper process holds the cache and the windows are separate processes, each a cold start.

For how a launch reaches the running app: the freedesktop application interface on the session bus, started on demand by the session; a socket of our own; the compositor as the broker.

## The decision

Six points were put to the owner, each with the coordinator's lean, as one question. The owner's answer:

> "option 1: Yes to all six leans: build it; I think the one difference with macOS is that we might exit the app on last window close, unless there's a status icon."

(The answer was first given without its last clause, and completed by the owner in the same minute.)

The six leans, as put:

1. Files starts at sign-in, with no window, so that even its first window is instant.
2. Only Files may stay running with no window and no indicator, for now; others are added by name when they need it.
3. When memory runs short, a system app with no window is ended without asking, before any dialog: it holds no unsaved work and comes back at the next launch.
4. A window that opens without the person having asked for it (no activation token) opens without the keyboard and asks for attention; it never takes the keyboard from where the person is typing. This changes what other toolkits' apps do too.
5. Every app of ours is one process with several windows, and a second launch reaches the first.
6. Files has no Quit; closing its windows is enough. (Changed by [D485](D485-an-app-with-no-window-is-not-shown-as-running.md): its Quit closes its windows.)

And from the design, accepted with them: the whole process stays (the first option above); a launch reaches the running app through the freedesktop application interface on the session bus; an app says it stays with one field of its declaration, known before the process starts.

**The owner's remark.** Point 5 was put "as on macOS". On macOS an app usually stays running after its last window closes. Here it does not: an app ends when its last window closes, unless it shows a status icon. That is the rule the owner already set for every app in [D173](D173-how-the-guarantees-are-kept-eight-choices.md), answer 5 ("Yes, but only if it shows a status icon."). Files stays without an icon by the exception of point 2.

So there are three cases:

- an app with windows only ends with its last window;
- an app that shows a status icon may stay while it shows it (the icon and what showing one needs are [Q200](../specs/open-questions.md), still open);
- a system app on the list of point 2, Files alone today, stays with no window and no icon.

The owner's wording is "might", so the coordinator records this as the rule in force, not as a point closed for good.

## Why

- The owner asked for an instant window; a helper process cannot give one, and the measured saving of a helper is about 18 MB.
- The exemption from "nothing runs unseen" was given for Files by name, so the list of apps that may stay starts with Files alone. This is the coordinator's reading of D85's refinement, accepted with point 2.
- The freedesktop interface is the one the session, Flatpak apps and other toolkits' apps already launch through, so one path serves all of them and the compositor is not a broker of launches.
- A window that takes the keyboard without the person's consent can capture what they type; D86 already says the desktop never lets an app take over.

Reasons the owner gave beyond the answer itself: none. The leans' reasons above are the coordinator's.

## What it costs, and what is accepted

- Files holds about 36 MB of private memory plus its cache from sign-in, on every machine, whether or not a Files window is ever opened.
- "New Window" in the same process needs several windows in one process, which the framework does not have in any of its layers. The first build reopens one window; several windows are a later, larger piece.
- A window from an app of another toolkit that is started without a token (from a terminal, say) will open without the keyboard once the compositor keeps point 4's rule.
- Any unsandboxed program of the person can call a resident app on the session bus, and can take an app's name before the app starts. The design bounds what a call can cause and has our launchers check who holds the name; it does not protect against a hostile unsandboxed program, which our services already treat as the person (D183). Both outside reviewers read this part before it merges.
- The figures are from a container drawing on the CPU. What a kept process holds on a GPU, and the image's cold start with Files, are still to be measured.

## Refined on 2026-12-23: what counts as asked for

Point 4 says that a window nobody asked for opens without the keyboard. Task T511 asked who may say that a window was asked for, and the owner answered:

> "option 1: Yes, every app may ask, under that rule; I think we can count opening in a terminal (and more generally: launched by another app) as a signal that triggers the 10s. That was it doesn't appear behind the terminal."

So, in place of an activation token alone:

- Every app may hand its window's activation to another, for the person's last press only, once, and for 10 seconds at most.
- A program that another app started because of the person's last press, a command typed in a terminal above all, counts as asked for by that press for 10 seconds: its first window comes forward with the keyboard. A later press ends that, and so does typing on.

The 10 seconds and what ends them were the coordinator's proposal, which the owner's answer accepts. Both were built on 2026-12-23 (T511).

Point 4 itself was built the same day. A window that opens gets the keyboard in these cases only, which are the coordinator's design under the owner's rule:

1. It comes with a good token.
2. It is the first window of a program that was started because of the person's last press.
3. It is a new window of the app that the last press went to, once, and not when that press was typing.
4. It is a new window of the app that has the keyboard.
5. Its app had the keyboard in a window that has just closed, as with a splash or a sign-in window: once, within 10 seconds, with nothing pressed since.
6. Nothing has the keyboard.

Any other opens under the window the person is in, and asks for attention. Until the desktop has a dock (T780) only the development strip shows that.

## Links

- `kit/docs/proposals/app-lifetime.md`: the design, its measurements, the steps and what it asks of the compositor, the session and the base system.
- [D85](D085-no-app-runs-in-the-background-unseen.md), which this refines for our own system apps; [D86](D086-the-desktop-always-takes-priority.md); [D183](D183-an-apps-name-only-restricts.md); [D501](D501-restoring-work-in-apps.md).
- Tasks T486 (the design and the first build), T511 (activation tokens in the compositor), T512 (the image checks of the session bus).
