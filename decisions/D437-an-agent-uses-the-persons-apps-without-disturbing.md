---
id: D437
title: An agent uses the person's own apps, signed in, on a desktop of its own that nobody sees, and never disturbs the person
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D5, D23]
specs:
  - specs/38-agents-use-apps.md
  - specs/05-agent-runtime.md
  - specs/02-desktop-environment.md
---

# D437: An agent uses the person's own apps without disturbing them

An agent works for one person, in that person's session. It may use the apps that the person allowed, with the person's data and sign-ins. It opens them in windows of its own, on a desktop that the person does not see. It never moves the person's pointer, never takes their keyboard, and opens nothing in front of them.

**Status:** decided on 2026-12-27 by the owner, answering task T1613. Nothing is built yet but a small trial.

## The five rules that were asked

The owner took all five as written.

1. **The person's app or a copy.** For "add these three things to my list" an agent uses the person's own app, once that app is allowed. For testing, it uses an empty copy on a screen that nobody sees.
2. **When the person is asked.** Once for each app, reading included. Then each time before something that cannot be undone or that goes to someone else. Not for each small change.
3. **What an agent never gets.** The system's own questions, passwords, terminals, windows hidden from screenshots, and any setting that would give it more rights.
4. **Apps that declare nothing.** They may be used once the person said yes to that app: buttons by name only, and never in a window where the person is typing.
5. **What the person sees.** A mark on the window and in the menu bar with the agent's name, one key that stops everything, and a list of what was done. The question about an app also offers to cut the agent's network.

## What the owner added

> Yes. But a few more things: Agents are always within the context of a single user, so there's no concept of lock screen, or even being locked. As long as the user is logged in, they can act.
>
> As much as possible, it would be ideal if agents could act on apps without clicking around. We might also want to do it in a way where they can click around without moving the user's cursor, nor moving the user's input focus. Essentially letting the agent act in a way that's not disturbing as much as possible. Same for opening windows that take focus.
>
> We also want the agent to have their own virtual desktop, where they can open the user's app without messing with the user's windows and state. So like opening another window of Chrome in their own hidden desktop, with Chrome being logged in just like the user, but without the window being visible to the user. The user should only be able to see that agent's desktop when they go to the agent's app and zoom on it (we'll figure out the exact interaction later). And that will be up to the agent's discretion.
>
> If they user asks them to act within an already opened window, OR we're in skydive mode (which will be a different kind of desktop anyway), then the agent acts on the user's windows (in a non-disruptive keyboard/mouse way), BUT if the agent want so to do background work that doesn't need a currently active window, they can just spawn apps/windows in their own virtual desktop and do the work there through the exact same APIs.

## What this means

- **Signed in is enough.** An agent goes on while the screen is locked. It has no part in the lock screen: it cannot see it, answer it or open it. It ends when the person signs out. A question for the person waits until they are back.
- **In this order:** what the app declares, then a control's own action by its name, and only then an input of the agent's own in that window.
- **Three places, one interface.** The agent chooses between its own hidden desktop and no window at all. The person's open windows are used when the person asks for it, or in the agent mode ([D89](D089-a-built-in-agent-mode.md)).
- **An app still has to be allowed.** The owner's rule 2 holds on the hidden desktop too: the agent there is signed in as the person.

## Context

Agents had a desktop of their own by [D5](D005-invisible-agent-desktops.md), and no access to the person's apps without a permission by [D23](D023-agent-access.md). The design until now read the two together: an agent's desktop ran inside its closed environment, with empty copies of apps. For work in the person's name it had to use the windows on the person's own screen.

## Options that were asked

1. All five rules as written (recommended, and chosen, with the additions above).
2. Agents only use their own empty copies at first, never the person's apps.
3. Point by point.

## Why

The reason the owner gives is that an agent should work in a way that disturbs the person as little as possible, and still with the apps as the person has them.

## Costs and accepted consequences

The first two are the coordinator's reading of what the decision asks for, not the owner's words.

- **The hidden desktop is part of the person's session.** A second window of a running browser belongs to the same running program, and that program speaks to one compositor. So the design of one compositor for each agent holds only for the empty copies. The agent itself still gets no connection to the compositor: it reaches windows only through the system's interface.
- **What a second window shares.** It shares the app's data: the history, the open account, the settings. "Without messing with the user's state" can hold for windows, focus and pointer, not for what an app writes down.
- **Signed in means in the person's name.** An app that declares nothing cannot say which button sends or buys. The system then cannot ask before that press; it says so when the app is first allowed.
- **No rule stops a trick in a text.** An agent that reads mail and has the network can be talked into sending something away. That is why the question offers to cut the network.

## What is open

- What happens with an app that allows only one window or one running copy: whether the agent waits, uses only what the app declares, or asks for the person's window.
- Whether an app that opens its last windows again after a restart also opens the agent's.
- How the person opens the agent's desktop from the agent's app, and what they can do there (T1927).
- How much of the graphics card a hidden desktop gets (Q64).

## Links

- [38-agents-use-apps.md](../specs/38-agents-use-apps.md)
- [D4](D004-agent-first-desktop.md), [D183](D183-an-apps-name-only-restricts.md), [D430](D430-when-an-unused-computer-sleeps.md)
