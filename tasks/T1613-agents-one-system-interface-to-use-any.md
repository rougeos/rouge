---
id: T1613
title: Agents: one system interface to use any app, and one standard way for an app to say what it can do
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T04:38Z
blocked: The declaration in the framework (T1952, Kit); then the service (T1928).
---

## Goal

An agent can use any app through one system interface, and an app of ours says what it can do in one standard way, as it does for its menus. No app has to build a server of its own for agents.

The owner, 2026-12-26: "Also: let's start now about generic ways that we'll let agents pilot other apps, so that it's baked in from the start. This way each app doesn't need to build a full MCP. For our apps, like [the reference app], they could declare a standard interface, in the same way that we do for menus, just for agents that get exposed through the OS MCP that we'll give them. That + some ways to have access to accessibility tree, click on things, take screenshots, and so on."

What exists already:

- D4: agents use the desktop's interface far more easily than elsewhere. Spec 02 section 4.2 proposes how: one tree of what is on the screen, stable names for controls, commands that apps declare, screenshots and clicks for the rest. It is from 2026-12-10 and nothing of it is built for agents.
- The framework's commands (D220, `kit/docs/commands.md`), which menus and shortcuts use, and the way the launcher asks an app for them (`kit/docs/proposals/app-commands-on-the-desktop.md`).
- D5 and D23: an agent has a desktop of its own that nobody sees, and does not reach the person's settings and apps without a permission.
- T747: the system's own actions, such as a setting, through the same interface.

What comes first is the part an app's author writes, because every app written before it exists would have to be changed later.

## Choice

Agents using your apps: are these five rules right?

A first trial works: an agent in a closed container found what an app of ours offers, used it and read the answers. Apps that offer nothing, such as Firefox, worked too, by pressing their buttons by name. What an app's author writes can be built now. These rules are yours.

a) Your app or a copy. For "add these three things to my list", an agent uses your own app, with your data, after you allowed that app. For testing or trying things out, it uses an empty copy on a screen of its own that you don't see.

b) When you are asked. Once for each app: "May this agent use Notes? It can read everything in it and change it." Then again each time, before anything that can't be undone or that goes to someone else, such as sending a mail. Not for each small change.

c) What an agent never gets. The lock screen, the system's own questions, passwords, terminals, windows hidden from screenshots, and any setting that would give it more rights.

d) Apps that offer nothing, on your own screen. Allowed once you said yes to that app. The agent presses buttons by their name only, and never while you are typing there.

e) What you see. A mark on the window and in the menu bar with the agent's name, one key that stops everything, and a list of what it did.

One thing no rule can prevent: an agent that reads your mail and has the network can be tricked by a mail into sending things away. The question in b) would therefore also offer to cut its network.

1. All five as written (Recommended)
2. Agents only use their own empty copies at first, never my apps
3. I answer point by point

Lean: 1

## Answer

- 2026-12-27T02:46Z option 1: All five as written (Recommended); Yes. But a few more things: Agents are always within the context of a single user, so there's no concept of lock screen, or even being locked. As long as the user is logged in, they can act. As much as possible, it would be ideal if agents could act on apps without clicking around. We might also want to do it in a way where they can click around without moving the user's cursor, nor moving the user's input focus. Essentially letting the agent act in a way that's not disturbing as much as possible. Same for opening windows that take focus. We also want the agent to have their own virtual desktop, where they can open the user's app without messing with the user's windows and state. So like opening another window of Chrome in their own hidden desktop, with Chrome being logged in just like the user, but without the window being visible to the user. The user should only be able to see that agent's desktop when they go to the agent's app and zoom on it (we'll figure out the exact interaction later). And that will be up to the agent's discretion. If they user asks them to act within an already opened window, OR we're in skydive mode (which will be a different kind of desktop anyway), then the agent acts on the user's windows (in a non-disruptive keyboard/mouse way), BUT if the agent want so to do background work that doesn't need a currently active window, they can just spawn apps/windows in their own virtual desktop and do the work there through the exact same APIs.

## Done when

- [x] One page: what an app declares, how it reaches the agent, what works for apps that declare nothing, and what each part costs; read by the desktop's and the apps' coordinators
- [x] The rules for permission are the owner's: which agent may use which app, what is asked first, what the person sees while it happens, and what an agent never gets
- [x] Tried end to end with a stand-in: an app of ours declares two actions and one thing to read, and an agent uses them through the system's interface with no code for agents in the app beyond the declaration
- [ ] The declaration is in the framework and in the guide for writing apps, and the work that follows has its tasks in each area

## Log

- 2026-12-26T11:13Z started
- 2026-12-26T11:16Z Read what exists: the commands (D220), how the launcher is to ask an app, the marks of sandboxed apps, the services' guide, the agent runtime spec, how an app is launched and lives without a window. Read the current text of the protocol agents use (MCP, 2026-07-28). Next: an outline of one page with the main choices, for the coordinator, before anything is built.
- 2026-12-26T11:17Z The outline is with the coordinator: what an app declares, the way to the agent, apps of other makers, the tools an agent sees.
  - Read for it: the current pages on Android's AppFunctions, Windows' agent registry, the web's WebMCP, a talk on Apple's App Intents, and MCP 2026-07-28.
  - Counted on a stored accessibility tree of ours, a window with tables: 312 objects are 26.9 KB as listed, and about 2.9 KB with only what has a name or can be acted on. A quick count, not the trial's measure.
  - Nothing is built or tried yet.
- 2026-12-26T11:17Z blocked: the coordinator's answer to the outline
- 2026-12-26T11:18Z unblocked
- 2026-12-26T11:18Z The coordinator accepted the outline, with points to work in.
  - Next: the trial of the main path with a stand-in app, the toolkits tried in a virtual machine of our image, then the page.
- 2026-12-26T11:28Z Tried the toolkits in our image, in a virtual machine: GTK 3, GTK 4, Qt 6, Chromium, Electron, Firefox and two apps of ours.
  - All give a tree with names and roles, and a named button works through its own action in each.
  - Setting a text by name works in GTK, Qt, Firefox and ours; Chromium and Electron have no such call, but focusing the field by name and sending keys works.
  - Chromium, Electron and Firefox give no tree by themselves in our sandbox: they ask a bus name that our rules for sandboxed apps close. A setting in their environment opens it.
  - Next: the trial of the declaration and the way through.
- 2026-12-26T11:34Z The trial works from end to end, 24 checks right: an app of three actions and one thing to read, declared once; a stand-in service; and an agent's place, a container with no network and one socket, calling with a real client of the protocol, both the new kind and the older one.
  - The same service also used four apps that declare nothing (GNOME's text editor, KWrite, Firefox, Chromium) by the names of their controls: 16 checks right.
  - Measured: an app with 40 commands is 3,770 tokens as 40 tools; the system's seven tools are 657, and one answer to a search about 700.
  - The virtual machine is stopped and removed. Next: the last reading, then the page.
- 2026-12-26T11:39Z The page is written: what an app's author writes, the way to the agent, other makers' apps, the tools with measured sizes, seven questions for the owner with a recommendation each, what others do, and nine pieces of work in order.
  - It is a proposal and waits for the coordinator's reading. Nothing is built in the product.
  - Not known: menus, scrolling and long lists in other makers' apps, what the accessibility tree costs an app, and how a real agent program does with the seven tools.
- 2026-12-26T11:40Z unchecked: One page: what an app declares, how it reaches the agent, what works for apps that declare nothing, and what each part costs; read by the desktop's and the apps' coordinators
- 2026-12-26T11:40Z The proposal and its trial are read by the coordinator and are in the specs: specs/38-agents-use-apps.md.
  - An app's author adds one table beside the shortcuts. For the Tasks app that is 20 new lines.
  - An agent sees seven tools, whatever the number of apps. In the trial it found actions, ran them and read answers, from a closed container.
  - Apps that declare nothing were used through what screen readers use: Text Editor, KWrite, Firefox and Chromium.
  - The desktop's and the apps' coordinators read it next. The rules of permission go to the owner.
- 2026-12-26T11:41Z asked: Agents using your apps: are these five rules right? A first trial works: an agent in a closed container found what an app of ours offers, used it and read the answers. Apps that offer nothing, such as Firefox, worked too, by pressing their buttons by name. What an app's author writes can be built now. These rules are yours. a) Your app or a copy. For "add these three things to my list", an agent uses your own app, with your data, after you allowed that app. For testing or trying things out, it uses an empty copy on a screen of its own that you don't see. b) When you are asked. Once for each app: "May this agent use Notes? It can read everything in it and change it." Then again each time, before anything that can't be undone or that goes to someone else, such as sending a mail. Not for each small change. c) What an agent never gets. The lock screen, the system's own questions, passwords, terminals, windows hidden from screenshots, and any setting that would give it more rights. d) Apps that offer nothing, on your own screen. Allowed once you said yes to that app. The agent presses buttons by their name only, and never while you are typing there. e) What you see. A mark on the window and in the menu bar with the agent's name, one key that stops everything, and a list of what it did. One thing no rule can prevent: an agent that reads your mail and has the network can be tricked by a mail into sending things away. The question in b) would therefore also offer to cut its network. (1: All five as written (Recommended); 2: Agents only use their own empty copies at first, never my apps; 3: I answer point by point)
- 2026-12-26T21:36Z Apps reviewed the proposal against one command each in Files, Preview and Notes (T1800). Four rules for the declaration come from it and are in spec 38, part a: no offered action moves the selection, a call is tied to one window and exact items, an answer says what is done, and "not known" is an answer of its own. The five questions to the owner do not change.
- 2026-12-27T02:46Z answered: option 1 (All five as written (Recommended)); Yes. But a few more things: Agents are always within the context of a single user, so there's no concept of lock screen, or even being locked. As long as the user is logged in, they can act. As much as possible, it would be ideal if agents could act on apps without clicking around. We might also want to do it in a way where they can click around without moving the user's cursor, nor moving the user's input focus. Essentially letting the agent act in a way that's not disturbing as much as possible. Same for opening windows that take focus. We also want the agent to have their own virtual desktop, where they can open the user's app without messing with the user's windows and state. So like opening another window of Chrome in their own hidden desktop, with Chrome being logged in just like the user, but without the window being visible to the user. The user should only be able to see that agent's desktop when they go to the agent's app and zoom on it (we'll figure out the exact interaction later). And that will be up to the agent's discretion. If they user asks them to act within an already opened window, OR we're in skydive mode (which will be a different kind of desktop anyway), then the agent acts on the user's windows (in a non-disruptive keyboard/mouse way), BUT if the agent want so to do background work that doesn't need a currently active window, they can just spawn apps/windows in their own virtual desktop and do the work there through the exact same APIs.
- 2026-12-27T02:55Z checked: The rules for permission are the owner's: which agent may use which app, what is asked first, what the person sees while it happens, and what an agent never gets
- 2026-12-27T02:55Z The owner's rules are recorded as D437 and written into spec 38, part e.
  - An agent belongs to one signed-in person, and a locked screen changes nothing for it.
  - It uses the person's own apps, signed in, on a desktop of its own that nobody sees, and it never moves the person's pointer or takes their keyboard.
  - An app is still allowed once before its first use, and the system asks again before what cannot be undone or reaches others.
  - New to the design: that hidden desktop is part of the person's session, because a second window of a running browser belongs to the same program. The desktop's part is T1927.
  - Next: the declaration in the framework (Kit), then the system's service.
- 2026-12-27T04:35Z checked: Tried end to end with a stand-in: an app of ours declares two actions and one thing to read, and an agent uses them through the system's interface with no code for agents in the app beyond the declaration
- 2026-12-27T04:35Z The framework's part is a task of its own now, T1952 (Kit); the system's is T1928 and the hidden desktop's is T1927. The third item is ticked from the trial of 2026-12-26: a stand-in app with three actions and one thing to read, used by an agent from a closed container.
- 2026-12-27T04:35Z blocked: The declaration in the framework (T1952, Kit); then the service (T1928).
- 2026-12-27T04:38Z checked: One page: what an app declares, how it reaches the agent, what works for apps that declare nothing, and what each part costs; read by the desktop's and the apps' coordinators
- 2026-12-27T04:38Z Kit has read spec 38 as a whole, Apps before it (T1800); their remarks are in the spec. T1952 comes in January, after the renderer's move.
