---
id: T1613
title: Agents: one system interface to use any app, and one standard way for an app to say what it can do
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T11:40Z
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

## Done when

- [ ] One page: what an app declares, how it reaches the agent, what works for apps that declare nothing, and what each part costs; read by the desktop's and the apps' coordinators
- [ ] The rules for permission are the owner's: which agent may use which app, what is asked first, what the person sees while it happens, and what an agent never gets
- [ ] Tried end to end with a stand-in: an app of ours declares two actions and one thing to read, and an agent uses them through the system's interface with no code for agents in the app beyond the declaration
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
