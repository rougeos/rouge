---
id: T1927
title: Desktop: an agent has a desktop of its own, and never disturbs the person's
status: in-progress
owner: t1927-agents-desktop
area: kit
created: 2026-12-27
updated: 2026-12-31T06:51Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T629
---

## Goal

An agent uses the person's apps without disturbing them: not their pointer, not the place of their keyboard, not their windows.

The owner, 2026-12-27 (T1613):

"We might also want to do it in a way where they can click around without moving the user's cursor, nor moving the user's input focus. Essentially letting the agent act in a way that's not disturbing as much as possible. Same for opening windows that take focus. We also want the agent to have their own virtual desktop, where they can open the user's app without messing with the user's windows and state."

"The user should only be able to see that agent's desktop when they go to the agent's app and zoom on it (we'll figure out the exact interaction later)."

"If they user asks them to act within an already opened window, OR we're in skydive mode (which will be a different kind of desktop anyway), then the agent acts on the user's windows (in a non-disruptive keyboard/mouse way)".

- It stands on the virtual desktops (T629) and on how agents use apps (T1613, the base system's).
- What an agent may do, and when the person is asked, is settled there and not here.

## Choice

When an agent works in your apps on a desktop you do not see, how do you look in on it, and does it stop while you are there?

What it is: you ask an agent to do something in an app, such as cropping a photo. So that it does not take your pointer or your keyboard, it works on a second desktop of its own, out of your sight. This is designed; nothing of it is built.

There are two ways to look in on it, both from the app where you talk to the agent:

- A live picture: a small view of the agent's desktop. You can only look. The agent goes on working.
- A visit: the agent's desktop fills your screen, and you can press and type there. A swipe brings you back.

I would build both as one movement: you zoom the picture until it fills the screen, and you are there. The picture comes first and is useful alone.

During a visit, the agent can do one of two things:

- Stop when you arrive and go on when you leave (my pick). Nothing moves under your hands, and it sees nothing of what you do there. To watch it work, you use the picture.
- Go on, and stop only in the window you use. You can help in one window while it works in another, but a page may change while you read it.

Either way, what you type into an ordinary field stays in the app, so the agent can read it later, a card number too. Password fields are always left out.

The name of this feature is a second question, in the thread below.

1. As you picked: a live picture that becomes a visit, and the agent stops while I am there
2. The same picture and visit, but the agent goes on while I am there, and stops only in the window I use
3. Only the live picture at first, no visit
4. Explain more

Lean: 1

## Thread

- 2026-12-31T00:26Z agent: Also combined from T2828 (Branding) so you can answer both behavior and name together:
  - What should we call the mode that lets you watch an agent work (kept in English across languages)?
  - Options: (1) Stage [recommended] — the agent's work is on display; (2) Deck — a separate surface; (3) Backstage — a workspace behind the desktop; (4) Vantage — a place to watch; (5) Wait for a prototype before naming it (or suggest another name).
- 2026-12-31T06:51Z agent: A second, separate question: what should this feature be called? The one name is for watching an agent at work, and it stays in English in every language. Please answer it here with the word itself; the numbers above are for the first question.
  - Stage: the agent's work is on display (my pick)
  - Deck: a separate surface
  - Backstage: a workspace behind the desktop
  - Vantage: a place to watch
  - Or a name of your own, or "later": then it gets its name once there is a prototype to look at

## Done when

- [x] One page: how an agent's desktop is made, shown and ended, which windows may be on it, and how an agent's input reaches a window without the person's pointer, keyboard or focus
- [ ] The owner has seen how such a desktop is opened from the agent's app
- [ ] In the compositor's checks: a window on an agent's desktop never takes the keyboard, never shows on the person's desktops, and costs no frame while nobody looks

## Log

- 2026-12-27T09:15Z assigned: t1927-agents-desktop
- 2026-12-27T09:16Z started
- 2026-12-27T09:20Z The plan of the page went to the Kit coordinator: what each of the ten points will say, a trial on a hosted runner, and the three questions I expect for the owner.
  - Read for it: the compositor's desktops, windows, tokens, frames, clipboard and globals, and the pages on several desktops, several people and captures.
  - Nothing is written yet; I prepare the trial's script meanwhile.
- 2026-12-27T09:21Z The Kit coordinator accepted the plan and the trial, with five additions: each case told suspended and not told, the wrong cases of the rule on who acted last, what ends a menu there, two questions for the owner instead of three, and what is left out of a picture.
- 2026-12-27T09:33Z The trial's first run told little: it looked for the app's answer too early. It waits now, and the second run also sends keys to one window's app alone.
  - One thing it did show: a second window that an app opens by itself, from a button pressed by name, comes with no usable token and opens on the person's desktop, behind the window they are in.
- 2026-12-27T09:47Z The trial's second run gave its answers (185 cases, GTK 4, GTK 3, Qt 6, Firefox, Chromium; run gh-52088696867).
  - A button pressed by name works in all five out of sight, told suspended or not.
  - Of the five only Qt stops drawing when told suspended, and it draws 4 ms after that is taken back. Firefox waits for the next callback, up to a second.
  - A window that an app opens by itself after such a press shows no token of the agent's in any of the five, and opens on the person's desktop.
  - Keys can be sent to one window's app alone, with no second seat: Chromium's field, which takes no text by name, took them.
  - A third run is on its way: menus in an app that has just started, and the person and the agent typing by turns in one app.
- 2026-12-27T09:59Z The trial's third run is read (run gh-52090299286), and the page stands: branch `kit/t1927-agents-desktop`, head 4ee8a07fb, `desktop/compositor/docs/proposals/an-agents-desktop.md`, 398 lines, with its line in the compositor's README.
  - Menus: one that holds no input stays open in GTK 3 and GTK 4, but it helped to choose a row in none of the five toolkits. It is a late piece.
  - Typing by turns in one app: the person's text was whole in all five. The agent's was whole in Qt, Firefox and Chromium, GTK 3 kept only its last turn, and GTK 4's field took no focus by name.
  - The table of places that go through all windows was compared with the source by a script. Fourteen callers were missing and most are added; what is left out is the test socket and a scene's own list.
  - No check of the compositor was run: nothing of its code changes on this branch.
- 2026-12-27T09:59Z checked: One page: how an agent's desktop is made, shown and ended, which windows may be on it, and how an agent's input reaches a window without the person's pointer, keyboard or focus
- 2026-12-27T10:00Z The page is read whole by the coordinator and taken, with three additions: what the agent may read during and after a person's visit, what it cannot use at first (a map, a drawing, dragging), and a pointer of its own as a later step. The base team reads what it asks of them; then the two questions go to the owner.
- 2026-12-27T10:02Z The Kit coordinator took the page with additions, and they are in: head 90efd4741, 398 lines.
  - A visit: while the person is on that desktop the agent gets no picture, no list of windows and no text. What they typed into an ordinary field can be read once they have left, and the page says so in its first section.
  - A pointer of the agent's own is a later step now (piece 12), with what it needs. It has not been tried, and needs the owner's word.
- 2026-12-27T10:02Z The base team has read the page: its service for agents fits the place it is given. To change before the owner's questions: a file dialog waits for the person, a start only where an app has a way to open a new window, and no agent's desktop for people before signing out and sleep are right too.
- 2026-12-27T10:04Z The points of the OS coordinator's reading are in the page: head 72870f45a, 399 lines.
  - A file dialog waits for the person, like the system's own questions.
  - While the person has an app open, the agent starts it only where the app's desktop file names a new window. Firefox and Chromium both do, by their public sources. Chromium's action takes no page, so there the agent has to type the address, which has not been tried.
  - No agent's desktop comes into a person's image before the stop key and the base's piece for sound, sleep and signing out.
- 2026-12-27T10:05Z asked: An agent can work in your own apps on a desktop you do not see. How do you get to see it, and what does the agent do while you are there? This is designed, nothing of it is built. The page is desktop/compositor/docs/proposals/an-agents-desktop.md, section 1 is the short version. HOW YOU GET TO SEE IT, from the agent's app: - A live picture. A small view of the agent's desktop inside the agent's app. You can only look. The agent does not notice and goes on, and several agents can be side by side. - A visit. The agent's desktop fills your screen like any other desktop, and you can type and press there. A swipe brings you back. My pick is both, as one movement: you look at the picture, and when you zoom it until it fills the screen, you are there. The picture is built first and is useful alone. WHAT THE AGENT DOES WHILE YOU ARE THERE (looking at the picture never stops it): - It stops when you arrive and goes on when you leave (my pick). One rule, and nothing moves under your hands. It sees nothing of what you do there. Against it: to watch it work you use the picture. - It goes on, and stops only in the window that you use. You can help in one window while it works in another. Against it: you both work among the same few windows, and a page may change as you read it. What is the same either way: text that you type into an ordinary field there stays in the app, so the agent can read it after you have left, a card number too. Password fields are always left out. What an agent cannot do at first: use a map or a drawing, drag something, press a button that has no name, or choose a file in a file dialog. Those wait for you, or come later. (1: As you picked: a live picture that becomes a visit, and the agent stops while I am there; 2: The same picture and visit, but the agent goes on while I am there, and stops only in the window I use; 3: Only the live picture at first, no visit; 4: Explain more)
- 2026-12-27T10:05Z The OS coordinator accepts the page from the base's side. Head 62ccc0ff0, 399 lines.
  - Section 6 now says what its rule stands on: a question of the system is known by its connection only as long as a piece that the compositor started draws it. The dialog itself (T1734) is not built, and that line is for its task.
  - Section 1 says that the browser of its story is Firefox at first.
- 2026-12-31T06:51Z reworded: When an agent works in your apps on a desktop you do not see, how do you look in on it, and does it stop while you are there? What it is: you ask an agent to do something in an app, such as cropping a photo. So that it does not take your pointer or your keyboard, it works on a second desktop of its own, out of your sight. This is designed; nothing of it is built. There are two ways to look in on it, both from the app where you talk to the agent: - A live picture: a small view of the agent's desktop. You can only look. The agent goes on working. - A visit: the agent's desktop fills your screen, and you can press and type there. A swipe brings you back. I would build both as one movement: you zoom the picture until it fills the screen, and you are there. The picture comes first and is useful alone. During a visit, the agent can do one of two things: - Stop when you arrive and go on when you leave (my pick). Nothing moves under your hands, and it sees nothing of what you do there. To watch it work, you use the picture. - Go on, and stop only in the window you use. You can help in one window while it works in another, but a page may change while you read it. Either way, what you type into an ordinary field stays in the app, so the agent can read it later, a card number too. Password fields are always left out. The name of this feature is a second question, in the thread below. (1: As you picked: a live picture that becomes a visit, and the agent stops while I am there; 2: The same picture and visit, but the agent goes on while I am there, and stops only in the window I use; 3: Only the live picture at first, no visit; 4: Explain more)
