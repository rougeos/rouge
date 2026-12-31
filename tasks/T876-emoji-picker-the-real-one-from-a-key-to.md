---
id: T876
title: Emoji picker: the real one, from a key to an emoji in any app
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-28T12:16Z
---

## Goal

A key opens the emoji picker over any app, and the chosen emoji lands in the text field in use (D147).

The look is settled: the owner approved it in T616 on 2026-12-23. This task is the system's part.

- The proposed shape is in `kit/docs/proposals/emoji-picker.md`, section 4: the compositor owns the key, a shell piece draws the picker, and the compositor puts the emoji into the field.
- It shares its path into text fields with input methods (T332) and dictation (D146).
- The emoji font is T131's.

Waits for the owner's four choices, asked here.

## Choice

Four choices before the real emoji picker is built. I recommend all four as written.

(1) The key: Control-Command-Space, as on the Mac. On a PC keyboard, Command is the Windows key.
People coming from Windows know Windows-period. It would not open the picker: on our desktop that is Command-period, which means Cancel on a Mac.

(2) When no text field is active, the key does nothing.
It could instead open the picker to copy an emoji. That can be added later.

(3) Some apps can't receive text from the picker: some games and terminals, and older apps made for X11.
There the picker still opens, says so, and copies the emoji you choose, so that you can paste it.

(4) Emoji names and search words come from Unicode's own lists, which cover many languages.
Their license lets us use, change and ship them for free, as long as its notice goes with them. The notice would go on the page of notices in Settings. The lists would not be under our MIT license, so they need your yes.

1. Yes to all four
2. Yes, but with no text field active, open it to copy an emoji
3. Yes, but Windows-period opens it too

Lean: 1

## Answer

- 2026-12-26T08:27Z wrote: 1. Yes. But let's also support the global key on mac keyboards. 2. Let's do nothing for now. 3. Why can't they receive text? Is the problem that we don't know where the cursor is? Could we paste it instead? Or even simulate the keyboard input or something? 4. Let's start an inventory in the repo of all the notices that will need to go in settings and that can get updated over time. Not with the actual notices, but the list to include.

## Thread

- 2026-12-26T08:29Z agent: Thank you, all four are taken. Your question on the third:
  - It is not about where the cursor is. An app only takes text from outside if it listens for it, and some games, terminals and GTK 4 apps listen for keys alone.
  - Your last idea is the promising one. The desktop can type the emoji as if from a keyboard that has that key, with nothing asked of the app. I had set it aside too early. It gets a trial now with about 30 real apps, GTK 4 and terminals among them.
  - Pasting for you is the weaker way: the paste key differs in terminals, does something else in some apps, and what you had copied would be replaced.
  - Where typing fails too, the picker copies the emoji, as in the question.
  - Keys: Control-Command-Space, the Globe key on a Mac keyboard, and Windows-period on a PC keyboard. On a Mac keyboard Command-period stays Cancel.
  - I read your fourth point as a yes to Unicode's name lists with their notice. Say so if it was not.

## Done when

- [ ] The owner's choices are recorded: the key, no text field active, apps that can't receive text, the names and their license
- [ ] A security design of what is new between the compositor, the picker and an app, read by both outside harnesses before anything merges
- [ ] The key opens the picker at the caret, and the chosen emoji lands in the field, in one of our apps, a GTK app and a Qt app
- [ ] Its opening has a measured bound: the first frame, with the page's emoji drawn

## Log

- 2026-12-23T14:56Z asked: Four choices before the real emoji picker is built. I recommend all four as written. (1) The key: Control-Command-Space, as on the Mac. On a PC keyboard, Command is the Windows key. People coming from Windows know Windows-period. It would not open the picker: on our desktop that is Command-period, which means Cancel on a Mac. (2) When no text field is active, the key does nothing. It could instead open the picker to copy an emoji. That can be added later. (3) Some apps can't receive text from the picker: some games and terminals, and older apps made for X11. There the picker still opens, says so, and copies the emoji you choose, so that you can paste it. (4) Emoji names and search words come from Unicode's own lists, which cover many languages. Their license lets us use, change and ship them for free, as long as its notice goes with them. The notice would go on the page of notices in Settings. The lists would not be under our MIT license, so they need your yes. (1: Yes to all four; 2: Yes, but with no text field active, open it to copy an emoji; 3: Yes, but Windows-period opens it too)
- 2026-12-23T14:56Z The four choices are in the owner's inbox. Nothing is built before the answer and the security design.
  - A correction to the goal: dictation is D146. Q146 is the open question on this picker's own design.
- 2026-12-23T14:58Z started
- 2026-12-23T14:58Z The security design is started, as a document only: who may insert, into which field, what an app learns, what a program of the person could fake, and what happens when the focus moves before the insert.
- 2026-12-23T15:07Z The security design is written: desktop/compositor/docs/proposals/text-insert.md, a0049c7b1 on kit/t876-text-insert, not pushed. It is for the coordinator to read. All of it is from reading code and the protocol; nothing was run.
  - One opening of the picker gives at most one emoji, from a fixed list, checked and inserted by the compositor alone, into the window that had the keyboard at the opening. If the keyboard would go elsewhere, nothing is inserted.
  - Not promised: the same field within that window. The protocol names no field, and our own renderer does not tell of a move between two ordinary fields, on purpose. A move to a password field is noticed.
  - The app keeps the keyboard's focus while the picker is open. Taking it away could end a rename, since our rename field commits its text when it loses the focus.
  - To try first: two receivers of the keyboard at once, and ordinary typing (dead keys, compose) in other toolkits once text input is offered to them.
- 2026-12-23T15:09Z The design is pushed on kit/t876-text-insert (a0049c7b1) and with the coordinator, who sends it to the OS coordinator. The question on text input for every app goes to the owner under T332.
  - Next, on the build machine: a trial of two receivers of the keyboard at once, which decides the shape. Then ordinary typing in other toolkits with text input offered.
- 2026-12-23T15:12Z Trial 1 is in the build machine's line (two receivers of the keyboard at once). Found while writing it: the picker's keys can be kept in the compositor as the volume keys are, and handed to the picker's own keyboard object. Smithay offers that without a change and without a second seat. Whether it works is what the run says.
- 2026-12-23T15:16Z Both trials now go in one job on the build machine, so that the line is waited in once. The first job had not begun and was stopped.
  - The second trial types the same keys in GTK 4, GTK 3, Qt 6, Firefox and Chromium, with text input offered and without: dead keys, compose, AltGr, shortcuts, a held key, fast typing. With it offered it also inserts emoji, and reads when each app asks for text.
- 2026-12-23T15:20Z The design has both coordinators' points (48c4452b6 on kit/t876-text-insert).
  - Added: what the key does when the picker is not running, keys that are dropped and never replayed, no serial for the app, and what the image's test of globals must hold.
  - Found on the way: the rule for menus takes the app in front for the one that holds the keyboard. With the picker open that is not so, and the rule must change with it.
  - Both trials wait in the build machine's line, 16th at 15:19Z. They decide the shape and whether text input can be offered to every app.
- 2026-12-23T15:23Z The design now has the picker as a part of the desktop's one program (D236), as the kit coordinator ruled: 31fd0315e on kit/t876-text-insert.
  - What follows from it:
  - The bar and the dock share the private protocol with the picker. The compositor's own checks are what bounds it.
  - A wrong request ends the picker's session, not the program's connection.
  - With the launcher's own field in use, the key opens nothing in the first version. This is for the coordinator to rule on.
  - What the panel adds to the program's memory is measured once T808 is there.
- 2026-12-23T15:30Z The kit coordinator accepted the four points on the one program, the limit for the desktop's own fields included. The design says so in its first section (055378f86).
  - The menus' rule has a task of its own, under this one. It is started after the trials.
- 2026-12-23T15:47Z Both trials moved from the build machine's line to two hosted runs, side by side. The first start of each ended in seconds: the container has no patch command. They run again with git instead.
  - The branch has main merged into it, for the hosted runs.
  - Two sentences from the OS coordinator go on the page with the results: nothing from a stranger is decoded in the desktop's one program, and a wrong request is logged with a count.
- 2026-12-23T15:56Z Both trials have run on hosted runners (51373069781, 51373092804, 51374222122).
  - Two receivers of the keyboard: it works. The app keeps the focus, is told nothing and gets none of the picker's keys. The picker is sent its keys by the compositor itself.
  - A change of Caps Lock made in the picker must be told to the app when it closes.
  - Typing with text input offered: unchanged in GTK 3, Qt 6, Firefox and Chromium.
  - In GTK 4, dead keys and Compose stop working once it is offered. GTK 4 then leaves them to the desktop.
  - An emoji put in lands right in all six kinds of app.
  - Next: a third trial of two ways around GTK 4's case is running.
- 2026-12-23T16:09Z Three ways around GTK 4's case, tried on hosted runners (51374797564, 51376225063).
  - The desktop speaks to an app only while the picker is open: ordinary typing is as before in GTK 3, Qt 6, Firefox and Chromium, and the emoji lands. The app answers in 0.3 to 4 ms. GTK 4 still loses its accents, from the offer alone.
  - The desktop does dead keys and Compose itself: GTK 4 is right again at a person's pace. When keys come faster than an app handles them, letters change places.
  - Not offered to GTK 4: possible if it is known as the app connects. Its library is there by then, and reading the list took 0.2 to 2 ms. An offer made at the first window comes too late for all but Qt.
  - A last run repeats accents typed very fast, in each way.
- 2026-12-23T16:16Z The design holds the trials' results and is ready for the two outside readers (67f230f77 on kit/t876-text-insert).
  - Recommended: text input offered to every app but GTK 4's, and used only while the picker is open. Typing is then as today in all five toolkits tried.
  - In a GTK 4 app the emoji is copied, and the person pastes it.
  - The desktop doing the accents itself is advised against: letters change places when an app gets its keys all at once.
  - Waiting: the owner's answers on T876 and T332, and the readers.
- 2026-12-23T16:45Z Both outside readers have answered, and the desktop's coordinator has said what to take from each. The page is rewritten once.
  - The rule turns round: text input is offered only to apps known to take it (GTK 3, Qt 6, Firefox, Chromium, our own). Every other app gets a copy. A mistake then costs an emoji pasted by hand, never lost accents.
  - Two trials run now on hosted runners. One starts about 30 real programs and notes what is known of each as it connects (51385441844). The other looks at the order of an emoji and the keys typed after it, in an app that is slow or stands still (51385435260).
- 2026-12-23T17:00Z Which toolkit an app is drawn with, tried with 33 real programs as they connect (run 51386869718): 31 connected, 30 were taken right.
  - All 8 with GTK 4 were known, which is what protects their accents. The wrong one is a game engine on SDL with GTK 3 in it only for its title bar; SDL and libdecor now rule out.
  - Electron is known by its GTK 3, so its typing is tried too (hosted run). Still waiting for the trial of the order of an emoji and the keys right after it.
- 2026-12-23T17:02Z An emoji with keys typed right behind it, tried in GTK 3, Qt 6, Firefox and Chromium, with slow and stopped apps among them (run 51387224976): 192 tries, all in order.
  - So the design holds no key back once the emoji is sent.
- 2026-12-23T17:15Z The design page is rewritten from the two outside readings (f008d7ea3 on kit/t876-text-insert, desktop/compositor/docs/proposals/text-insert.md). Its last section lists each finding, whether it held and what was done.
  - Text input is now offered only to apps drawn with a toolkit that was tried; every other app gets the emoji as a copy. The picker gets its keys from the compositor over its private protocol and never has the keyboard's focus.
  - Electron was tried last (runs 51388618331 and 51390452674): it types as Chromium does, and an emoji with keys right behind it keeps its order there too, 240 tries of 240 with the others.
  - The page is with the desktop's coordinator.
- 2026-12-23T17:17Z The desktop's coordinator read the rewritten page and accepted it as the design to build, once the owner has answered T332 and this task.
  - Three rulings are in it now (a8b820bed): the picker's keys come over the private protocol; a window or a notification closes the picker only over the caret's place or the whole window; every press of the key leaves a line in the log, also when nothing opens.
  - For the design round with the owner: what the key says when it can't open.
  - Next: a trial, thrown away after, of a surface that draws its field as focused without having the keyboard.
- 2026-12-23T17:29Z Tried: a field in a surface of ours that never gets the keyboard, given its keys by a call (run 51392971598). It works with no change to the renderer.
  - It is drawn as one with the keyboard, to the pixel, and its caret blinks once the framework tells the renderer that the surface never takes the keyboard. Letters, accents, arrows, selection, Return and Tab do what they should, and the app under it kept the keyboard and typed on.
  - Found: keys sent before the panel is there are lost. A second short run looks for the moment from which none is.
- 2026-12-23T17:36Z The first keys (run 51394771819): sent as the panel is asked to open, some are always lost; sent from its first picture on, none, 24 times of 24. So the compositor keeps them until the panel says it is shown.
  - It is in the page (251f75c59). Nothing more is to be tried before the owner has answered here and on T332, but for what the page lists as tried with the part that rests on it.
- 2026-12-26T08:27Z answered: 1. Yes. But let's also support the global key on mac keyboards. 2. Let's do nothing for now. 3. Why can't they receive text? Is the problem that we don't know where the cursor is? Could we paste it instead? Or even simulate the keyboard input or something? 4. Let's start an inventory in the repo of all the notices that will need to go in settings and that can get updated over time. Not with the actual notices, but the list to include.
- 2026-12-26T08:28Z -
- 2026-12-26T08:29Z The owner, in the chat right after this answer: "For the emoji response I just wrote: is Windows + period the standard on windows? If so, I would also support."
  - It is: Microsoft's list of shortcuts gives Windows key and period, or semicolon, for the emoji panel on Windows 10 and 11.
  - So the keys are: Control-Command-Space everywhere, the Globe key on a Mac keyboard, Windows-period on a PC keyboard. On a Mac keyboard Command-period stays Cancel (the coordinator's design): the compositor knows which keyboard a press came from.
  - The Globe key: pressed and let go by itself. To find out: whether it reaches us from each kind of Mac keyboard, and that Fn with another key never opens the picker.
  - With no text field active the key does nothing (the owner's second point).
  - The third point, typing the emoji as if from a keyboard, gets a trial of its own before anything is built. It was set aside on the page as an open interface for programs. Here the compositor itself would do it, so that reason does not hold.
  - The fourth point is taken as a yes to Unicode's lists with their notice, and starts an inventory of notices, as a task of its own.
- 2026-12-26T08:45Z The keys: the Globe key arrives as a key of its own, so it can open the picker. It opens as the key is let go, and only if no other key, click or scroll came while it was held, since the same key also changes the function and arrow keys. A PC keyboard with an emoji key of its own opens it too.
- 2026-12-26T10:48Z assigned: kit-coordinator
- 2026-12-28T07:01Z How text reaches another maker's app is now written by T1922's first piece (text input in the compositor), which the emoji picker uses too. What the picker may hand to such an app is the question in T332.
- 2026-12-28T12:16Z From T1796 (D257), for whoever builds the emoji keys:
  - Windows-period opens the picker only with Control chosen. With Command chosen it is Command-period, which is Cancel.
  - Control-Windows-Space and the Globe key stay with either.
