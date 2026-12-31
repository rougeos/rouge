---
id: T741
title: One key shows every shortcut, and the quick launcher finds an app's menu items
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-31T03:54Z
preview: canvas kit/t741-round-2: Launcher: an app's commands
---

## Goal

The owner, 2026-12-23, answering the review of Omarchy (T607): "One key shows shortcuts is nice to add to the framework. Having an app's menu items show in the quick launch is a nice add (let's try it!)."

Two uses of one thing: the commands an app declares (T094, D220), with their names, shortcuts and places in its menus, reach the desktop.

- **One key shows every shortcut** of the focused app and of the desktop, searchable, and runs the one picked.
- **The quick launcher (T143) finds the focused app's menu items** beside apps and files, shows where each one is in the menus, and runs it. This is a trial: the owner judges it in use.

What to settle in the design: how an app hands its commands to the desktop (ours first; other toolkits' apps only where they already publish a menu, Q161), that an app without the focus is never asked or run, how a result says which app it belongs to, and what a disabled command looks like.

## Choice

May every app a person installs put its menus in the bar at the top of the screen without asking, or should the person be asked for each app?

On 2026-12-28 you said yes to the bar showing the menus of apps that others make. One question is still open,
because of another rule of yours: an app that a person installs may do nothing until it is allowed to. Who allows this
one: you, once for all apps, or the person, for each app?

**An example.** Somebody installs a drawing app with File, Edit, View and Image menus.

- **In the bar:** with the drawing app in front, the bar shows its name, then File, Edit, View and Image, as on a Mac. The
row of menus inside its window is gone.
- **In the launcher:** with the drawing app in front, the person opens the launcher and types "flip". It finds the app's own "Flip
Image", under the app's name.

**What the app gets from it.** Its words show in two places that belong to the system. A bad app could name a menu item
"Restart Computer". It could not restart anything: the app would only hear that the item was chosen. The app's name
stands beside its words, in the bar and in the launcher. The app also notices when its menus are opened, and when the launcher is opened while the app is in front. It
is not told what the person types in the launcher.

**The choices**

(1) **Yes for every app, with no question.** Menus are in the same place for every app that has them, from its first
start. The price: a bad app can show misleading words there until the person removes it. (A switch in Settings to turn
it off for one app can come with this choice too, if you want it.)

(2) **Ask the person, once for each app.** At its first start the system asks "May the drawing app show its menus in the bar
at the top?". After a no, its menus stay in its window, and the person can change that later in Settings. What it
gains: nobody sees an app's words in the bar without having agreed. The price: one more question for every app that has
menus, beside those about the camera and the microphone.

(3) **No, only the apps that come with the system.** Installed apps keep their menus in their windows, as on Windows, and the
launcher finds nothing inside them. What it gains: the bar and the launcher only ever show our own words. The price: menus
are at the top for some apps and in the window for others.

**Our pick is 1.** The app gets little, and its name stands beside what it shows.

**The same in all three**

- Some apps have no menus of this kind, many of those written for the Linux desktop GNOME among them. The bar shows only
their name.
- An app can only put its own menus there. If it tries to pass off another app's menus as its own, the bar shows nothing
and the other app is not touched. We have tested this with made-up apps that try, not yet
on a finished system.
- One exception to your rule that no app may read another app's menus: a few apps ask, when they are installed, to talk to one
other app by its name. An app that was given that can also read that app's menus, because both go the same way. Every other
app cannot.

1. Yes for every app, with no question
2. Ask the person, once for each app
3. No, only the apps that come with the system

Lean: 1

## Answer

- 2026-12-31T02:13Z option 1: Yes for every app, with no question; It's only when the app is focused, so the risk is minimal.

## Thread

- 2026-12-23T23:13Z agent, iteration 1: Both are there to try, over the Files prototype: one key that shows every shortcut, and the launcher finding the commands of the app in front.
  - The list of shortcuts opens with Command-?. With nothing typed it is a sheet in two columns: Files' shortcuts under the titles of its menus, then the desktop's own. Type to find one; Return or a press runs it. What cannot run now is dimmed.
  - The launcher opens with the switch over the screen, since Command-Space is the Mac's own. Type "new": the apps come first, then at most four commands of Files, each with the menu it is in and its shortcut.
  - What you pick runs in the Files window behind. Documents, Downloads and New Folder are real there; the notes beside the screen say which ones only pretend. The icons are the stand-ins of apps that have no drawing yet.
  - Not built yet: how a real app hands its commands to the desktop. The design is written, and question 3 is about it.
  - your turn: how do the two look and feel, and three questions, each with what I would pick.
  - 1. Which key shows the shortcuts? Command-? is my pick: on a Mac it opens the Help menu's search, which finds menu items. The others are holding Command, as on an iPad, or Command-K, near what Omarchy does.
  - 2. In the launcher, a command that cannot run now: left out, or dimmed after the others? Left out is my pick. The second switch over the screen shows both; type "co" to compare.
  - 3. You decided in D151 that our apps publish their menus through the protocol proposed for all Linux desktops, early, even if it is not ready. Reading for this, I found that it is still not agreed after several years, and that with it any program you run could run an app's commands. May our own apps use a small protocol of ours for this instead, between our apps and our desktop only? Yes is my pick. The desktop would still read the menus that other makers' apps publish, as a step of its own.
  - And may another maker's app, built on our framework, use ours too? It would learn that you opened the launcher while its window was in front, but nothing of what you type. My pick: yes, but only after you have used the first build with our own apps.
- 2026-12-26T10:39Z owner: - CMD+? works.
  - Also show the same commands in search results when typing in the normal launcher. And we might have icons to the right of the search bar in the normal launcher to go to the command view.
  - The commands keyboard interaction (previous next) is a bit weird right now. It goes from one column to the next for the same app before going to the next.
  - The difference in color between enabled/disabled commands is not strong enough.
  - When using the keyboard to scroll, the autoscroll should respect the window padding rather than aligning the last item to the bottom edge.
- 2026-12-26T11:46Z agent, iteration 2: Your five remarks are drawn, in Open Preview, on the launcher as it is today. Command-? stays.
  - Typing in the launcher finds Files' commands under the apps. A command that cannot run now is left out there.
  - A button at the right of the search field turns the launcher into the list of shortcuts, and there back to the apps.
  - The arrows in the list: Up and Down stay in your column and go on into the desktop's part under it; Left and Right go to the row at the same height in the other column, or the nearest.
  - What cannot run is now the same faint color everywhere, the one proposed in the faint text round.
  - A scroll by the keys keeps the panel's margin above or under the selected row, and at the first row you see the titles again.
  - To look at: type "new" or "do"; then press the button, and go down the list with the arrows. The button above the screen opens the launcher again, since Command-Space is the Mac's own.
  - your turn: is it right now, or what to change? If the look is right, one question is in your inbox too.
- 2026-12-27T02:49Z owner: Ok. That all looks good. Let's make sure we can still go from launcher to shortcuts through the shortcut key even after the launcher is open, and same in the other direction (launcher shortcut when keys are open).
- 2026-12-27T02:50Z agent, state: Working on it: each of the two keys from the other panel. A few minutes.
- 2026-12-27T02:53Z agent, iteration 3: Each key now goes to its own panel from the other one too.
  - In the launcher, Command-? turns it into the list of shortcuts, with or without something typed.
  - In the list, the launcher's key turns it back. Command-Space is the Mac's own, so in this preview press Control-Space instead; on Rouge it is the launcher's own key.
  - Each key still puts its own panel away.
  - Tried with the real keys on Linux, not with the Mac's keyboard in your window.
  - Your answer about the protocol is received. I come back to you here on your two points.
- 2026-12-27T02:53Z agent, state: Your two points: reading the proposed standard and working out the plan for other makers' apps. About half an hour.
- 2026-12-27T02:58Z agent: Your two points, short. The detail is in the proposal page.
  - Same protocol for this and the top menus? Yes. One question to the app serves all three; the top bar also asks to be told of changes.
  - The proposed standard: the app puts its whole menu on the system's message bus. The desktop reads it there and tells the app "item 12 was chosen". Any program of yours can do both.
  - Ours: the app hands its commands to the desktop over the connection its window already has. Only the desktop can ask. We keep it up ourselves.
  - Choosing ours costs this: other makers' apps would have to do something for us, which they will not. So for them we read what they already publish. It is both, not one against the other.
  - The proposed standard was not agreed as of late November (a MATE desktop change of November 30 was still waiting for it), and I found nothing that ships it. I could not read its own text: its site refuses automated readers.
  - Your idea for other makers' apps works, as a file of ours in our registry (AppStream has no field for it), with the desktop pressing the shortcut. What that way cannot do:
  - An item with no shortcut: it is not listed.
  - A gray or ticked item: it shows as any other, and picking a gray one usually does nothing.
  - A shortcut you changed in the app: another command may run, or nothing happens.
  - A new version of the app: nothing is listed until the file is updated.
  - Another language: rows may not read like the app's menus, and a translated shortcut may run another command.
  - A dialog in front: the dialog gets the key.
  - So: nothing that deletes, sends or quits; nothing without a modifier key while you are in a text field; and each file checked against the real app.
  - I am now looking at what three other apps publish today, to see how much the file is needed.
- 2026-12-27T03:18Z agent: What three apps publish today:
  - Qt 6: its whole menu, with shortcuts and what is gray, as soon as the desktop says it takes menus. The app needs nothing. So Qt apps need no file from us.
  - GTK 4: no menu at all, only a few internal action names with no titles.
  - Electron: nothing.
  - So for apps like the last two the file is the way, if we want them.
  - One thing to know, from Qt's documentation: a Qt app that hands its menu to the desktop stops showing it in its window, so we ask for menus only once our top bar shows them.
- 2026-12-28T10:12Z owner: What protocol do Qt apps use for that?
- 2026-12-28T10:44Z agent: To your question, what Qt apps use: a protocol called DBusMenu.
  - The app puts its whole menu on the session's message bus: titles, shortcuts, what is gray and what is ticked. A desktop that wants menus says so on the same bus, and then Qt apps send theirs by themselves. KDE's desktop uses it for its menu bar at the top.
  - We tried it with one Qt app: its whole menu came, with nothing changed in the app.
  - The proposed standard is not another menu format. It only tells the desktop which window a menu belongs to, and the menu itself stays in DBusMenu or in GTK's own form. It was not agreed yet when we last looked, at the end of November.
  - So reading Qt apps' menus does not depend on the standard, and with my pick (1) we do it from the start: our apps use ours, Qt apps' menus are read as they send them today.
- 2026-12-28T10:49Z owner: Ok. We can do that. Use our own standard as part of windows API, and also support the DBus one. We should also prevent other apps from reading the menu of a different app. We should also make sure that our protocol allows updating the menu while the window is already open (to remove an item, or gray out).
- 2026-12-28T14:03Z agent: A correction to what I wrote on December 27: Electron apps do give their menus to the desktop, whole, as Qt apps do, so our menu bar and launcher will be able to show them. My first test was faulty; of the apps I tried, only GTK's still need a way of their own.
- 2026-12-28T23:40Z agent: What the round left open, as it is built now. None of it waits for an answer.
  - A command that is in none of the app's menus says "In Writer" in gray, where the others say their menu.
  - There is no row for emoji and symbols: the desktop has nothing for it to open yet.
  - Keys that the list cannot run for you, such as Command-Tab, are not in it.
  - A command that is on has its check in the launcher. In the list it has none, and a screen reader says "On".
  - From the launcher the shortcut key goes to the list, and from the list the launcher's key goes back.
- 2026-12-31T02:14Z agent: Recorded: every app shows its menus at the top and in the launcher, without asking. It already works this way, so nothing changes on your computers. Open is only your trial: whether an app's commands stay in the launcher after you have used them for a while.

## Done when

- [x] The interface between an app and the desktop is written: what an app says of its commands, when, and what the desktop may ask it to do
- [x] A design round in the canvas for the list of shortcuts, and one for menu items in the quick launcher, each judged by the owner
- [ ] Built for our own apps, checked by behavior, and the owner has said whether menu items stay in the quick launcher

## Log

- 2026-12-23T22:47Z assigned: t194-overlays
- 2026-12-23T22:48Z started
- 2026-12-23T22:54Z The page is written: kit/docs/proposals/app-commands-on-the-desktop.md, on kit/t741-shortcuts-page. No code and no picture.
  - At the key, the compositor asks the window that has the keyboard, once, over that app's own connection. The app answers with one list, and the launcher names a row of it to run.
  - Found on the way: none of our apps declares a menu (Files has five commands), so the trial in the launcher needs menus in Files first. Copy and Paste picked from outside do not reach a text field yet. The core keeps one list of commands a program, not one a window.
  - Three questions are the owner's, each with a pick. The first touches D151.
- 2026-12-23T23:04Z The page is accepted by the coordinator as the design to put forward, with one correction made: the first build offers the protocol to programs outside a sandbox only.
  - The design round is drawn, on kit/t741-shortcuts (d191fae2e): one entry, the launcher with the commands of the app in front and a list of every shortcut, over the Files prototype, where a picked command runs.
  - The panels are the launcher's own components from kit/t972-framework. The types and the package's 9 tests pass.
  - Not looked at yet: the pictures wait for main's module for the Mac, so that nothing compiles there.
  - Copy, Paste, Undo and Select All picked from a menu are a task of their own, T1094. One list of commands a window comes with T820's step 2.
- 2026-12-23T23:13Z preview: canvas kit/t741-shortcuts: Launcher: an app's commands
- 2026-12-23T23:13Z Iteration 1 is posted, on kit/t741-shortcuts (532e80144); waiting for the owner.
  - Looked at before the post, in pictures taken off screen in light and dark: the list of shortcuts, empty and with a text; the launcher with apps and commands, with commands only, with a command that cannot run, and with nothing found.
  - Changed after looking: the list is a sheet in two columns until something is typed, since in one column a name and its keys were too far apart; the app's name is over its menus; a command that cannot run comes after the others and is never the selected one.
  - Not tried by hand: no window was opened, so the keys and the presses are for the round.
  - The three questions are in the post, D151's last.
- 2026-12-23T23:14Z The launcher's rows always show the shortcut, the check before it when the command is on (the coordinator's remark; the same entry, no new iteration). Looked at in a picture. The page says the same.
- 2026-12-24T02:26Z The page is on main in 1216500c4.
- 2026-12-26T10:48Z assigned: t741-commands
- 2026-12-26T10:50Z started
- 2026-12-26T10:50Z Round 2 begins on kit/t741-round-2, from 1c732f786: the round carried onto the launcher as it is now, TypeScript only.
- 2026-12-26T11:14Z Base changed to main (6beff9b31) at the coordinator's word: main has all the round needs, and a Mac module ready for it.
- 2026-12-26T11:17Z Round 2 built on kit/t741-round-2 (0b5da84c1). Seen off screen in light and dark at scales 1 and 2. The order of the arrows passes a plain Node test, seen to fail with the old order. A hosted job (gh-51940036904) now tries the keys and the padding on the real panels.
- 2026-12-26T11:33Z Round 2 drawn and tried, kit/t741-round-2 at 500bc17c1, sent to the coordinator before it is posted. Hosted job gh-51941140152: 0 failed of 96 on the real panels; each of three faults put back was caught (18, 27 and 1 failed). The launcher's own check (launcher.py) has not run.
- 2026-12-26T11:46Z preview: canvas kit/t741-round-2: Launcher: an app's commands
- 2026-12-26T11:46Z asked: If the look is right, one question: may our apps and our desktop use a small protocol of our own to hand an app's commands to the launcher? For a launcher to list an app's commands, the app has to tell the desktop what they are. You had decided our apps would use the protocol proposed for all Linux desktops. It is still not agreed, and with it any program you run could run an app's commands. (1: Yes: only our desktop can ask. We maintain it ourselves, and the menus of other makers' apps would be read separately, later.; 2: No: we follow the proposed standard, which may still change under us, and any program of yours could run an app's commands.)
- 2026-12-26T11:46Z Iteration 2 posted with the preview on kit/t741-round-2, and the protocol question (D151) asked. The launcher's own check (launcher.py) has not run on this yet; a hosted job runs it now.
- 2026-12-26T11:55Z The launcher's own check (launcher.py) passed on kit/t741-round-2 at 500bc17c1: hosted job gh-51943631034, 39 PASS lines, no FAIL or UNJUDGED, exit 0. Two earlier tries ran no check: the job script lacked a folder, then a test bundle.
- 2026-12-27T02:49Z Owner, in the thread, on iteration 2: "Ok. That all looks good. Let's make sure we can still go from launcher to shortcuts through the shortcut key even after the launcher is open, and same in the other direction (launcher shortcut when keys are open)."
- 2026-12-27T02:52Z answered: To be clear: we would be using the same protocol for this and for the top menus? Two things: - Give me context on the shape of the proposed standard. - Give me a plan for what we could do to support this in 3rd party apps in the beginning. What about maybe a new section of the flatpak appstream that describes the menus (with localization), and the corresponding shortcuts. In that "compatibility mode" the OS would send the shortcut keys to the app so that it would be seen by the app in the same way as the user doing it on the keyboard. We could use agents to fill the appstream in our own registry where many 3rd party apps will be hosted.
- 2026-12-27T02:52Z Owner, answering the protocol question: "To be clear: we would be using the same protocol for this and for the top menus? Two things: - Give me context on the shape of the proposed standard. - Give me a plan for what we could do to support this in 3rd party apps in the beginning. What about maybe a new section of the flatpak appstream that describes the menus (with localization), and the corresponding shortcuts. In that \"compatibility mode\" the OS would send the shortcut keys to the app so that it would be seen by the app in the same way as the user doing it on the keyboard. We could use agents to fill the appstream in our own registry where many 3rd party apps will be hosted."
- 2026-12-27T02:52Z Both keys work from the other panel (d73843eef; hosted gh-52046815372: 5 checks, 0 failed, Linux keys; Control-Space stands for Command-Space in the canvas, not tried on a Mac). Posted to the owner
- 2026-12-27T02:57Z The owner's two points drafted: the proposal page's new part (427a28d94 on kit/t741-round-2) and a short answer, with kit-coordinator to read before it is posted. The proposed standard's own file could not be read (its site refuses automated readers); no other maker's app was tried
- 2026-12-27T02:58Z asked: May our apps use our own small protocol for their menus, instead of the proposed standard (D151)? (1: Yes, ours for our apps, and read the menus other apps publish (the file in our registry comes last); 2: The proposed standard for everything; 3: Explain more)
- 2026-12-27T02:58Z Posted the answer to the owner's two points in the thread and asked the protocol question again, with three options. Next: what three other apps publish (GTK 4, Qt 6, Electron), on a hosted runner
- 2026-12-27T03:12Z Tried what three apps publish (hosted gh-52048607053): Qt 6 its whole menu once a desktop takes the registrar's name; GTK 4 Text Editor only action names; Electron nothing. On the page; follow-up for the thread with kit-coordinator
- 2026-12-27T03:18Z Posted the three apps' result in the thread as a note. Waiting for the owner's answer on the protocol
- 2026-12-28T10:12Z answered: option 3 (Explain more); I gave feedback.
- 2026-12-28T10:44Z asked: Should our own apps give their menus to the desktop by a small protocol of our own, rather than by the one proposed for all Linux desktops? The top menu bar and the launcher both need an app's menus. You decided on 2026-12-15 to support the proposed standard early. You then asked for its shape, a plan for other makers' apps, and what Qt apps use. What differs for a person: - With ours, only the desktop can read an app's menu and press an item in it. It works as soon as we build it, and we keep it up ourselves. - With the proposed standard, any program on the person's session bus can read an app's menu and run its items. It is not agreed yet, and may still change. The same in both cases: Qt apps send their whole menu already (by DBusMenu, which KDE uses), and we read it. GTK 4 and Electron apps send nothing today, so for them the file in our registry that you proposed comes last. (1: Yes: ours for our apps, and we read what other apps send; 2: No: the proposed standard for ours too; 3: Explain more)
- 2026-12-28T10:49Z answered: I gave feedback.
- 2026-12-28T10:53Z Owner revisited the protocol choice (2026-12-28): do not build a custom menu protocol. Use the existing standard (DBusMenu + org_kde_kwin_appmenu_manager on Wayland, with xdg-appmenu later if finalized) for our own apps too, lock down D-Bus so no app can read or invoke another app's menu, and make the framework plug-and-play (apps declare standard commands/menus and the framework pipes them automatically with live updates).
- 2026-12-28T11:03Z The owner's word in the thread, 2026-12-28 10:49Z: "Ok. We can do that. Use our own standard as part of windows API, and also support the DBus one. We should also prevent other apps from reading the menu of a different app. We should also make sure that our protocol allows updating the menu while the window is already open (to remove an item, or gray out)."
  - After it, the choice was looked at again (10:53Z, above): no protocol of our own. One path, DBusMenu, for our apps and others'.
  - What stays from the thread: no app reads another app's menu, and a menu changes while its window is open.
- 2026-12-28T11:04Z Redesign started on kit/t741-dbusmenu (from main): DBusMenu for our apps and others', per the direction of 2026-12-28 10:53Z. Docs only
- 2026-12-28T11:09Z New page on kit/t741-dbusmenu: menus by DBusMenu (lazy, per window), sender check and nameless connection, the owner-of-the-address check, limits, licenses, build order.
  - Found: the crate wayland-protocols-plasma 0.3.12 carries appmenu.xml as LGPL-2.1-or-later; upstream's file today says MIT, so take that one and not the crate.
  - Largest unknown: whether Qt names a Wayland window's menu to a compositor that is not KWin; a trial comes first.
  - Asked os-coordinator five questions on the bus filter.
- 2026-12-28T11:15Z OS answered the bus-filter questions from the shipped source (image test: T2367): the nameless menu connection is out of other sandboxes' reach. The page now says so, with their conditions.
- 2026-12-28T12:47Z Handoff: kit/t741-round-2 143a5cff1 (look accepted, not landed) and kit/t741-dbusmenu 12da8c4fa (page, awaits review).
  - Left: land the page; drop the launcher's two workarounds and land round 2, taking the page from kit/t741-dbusmenu; then the menu-address trial.
- 2026-12-28T12:47Z Design page: kit/t741-dbusmenu 12da8c4fa, docs only, not read by the coordinator yet; it lands together with the refinement of D151.
  - Leans on its two questions: a program that was given talk to another app's name can read that app's menu: accepted, and said when it is given; menus of GTK apps later (T2300)
  - The protocol's file is taken from upstream under its MIT header. The first piece to build is a trial: do Qt and Electron give a window's menu address to a compositor that is not KDE's?
- 2026-12-28T12:56Z started
- 2026-12-28T12:56Z Resumed. Round 2 merges main (807a5e13d) now, and the trial of the menu address starts beside it
- 2026-12-28T13:00Z Round 2 has main in it (d5bca1910, kit/t741-round-2): the launcher's two workarounds are gone and four new texts have drafts in seven languages. Hosted jobs run beside each other: gh-52300054288 (the padding, with the framework's repair taken out as the fault), gh-52300082435 (the focus, the same), and one for types, unit tests and pictures. The page's two questions are settled on kit/t741-dbusmenu (32312a8e4)
- 2026-12-28T13:10Z The menu-address trial has run (gh-52300846117, kit/t741-appmenu-trial, not for landing; our compositor with KDE's interface, 11 rows, both controls seen): Qt 6 tells our compositor its window's menu address by itself, with nothing of KDE's installed, once the registrar's name is owned
  - Qt 5 does so only with KDE's theme; without it, it calls the registrar with a window number
  - Electron takes the interface and gives no address, but calls the registrar with a menu path. So "Electron publishes nothing" (2026-12-27) was wrong: that trial's registrar answered no calls. A second round reads that menu
  - The launcher's two workarounds are gone and the framework carries both: padding 0 of 96 failed, 18 with the repair taken out (gh-52300054288); focus 0 of 5, 4 with it taken out (gh-52300082435)
  - Round 2 is on main f2a40ee49 now, at e7d9e5a7c. A color name that main had removed was still in the canvas entry; repaired
- 2026-12-28T13:12Z Round 2 at e7d9e5a7c: its hosted parts are green (gh-52300054288, gh-52300082435, gh-52301331713 with types, unit tests, scrolling and 14 pictures at each scale, looked at); the one whole kit run is 52302199675. The trial's second round is gh-52302166218
- 2026-12-28T13:26Z The trial's rounds two and three (gh-52302166218, gh-52303264126): Electron 45 does give its whole menu to the registrar, by the same dbusmenu as Qt, when the library libdbusmenu-glib is there; without it, it keeps its menu in its window
  - Both Qt apps and Electron take the menu out of their window once the registrar's name is owned (seen in pictures), so the name is owned only once our bar shows menus
  - The whole kit run of round 2 (52302199675) goes on
- 2026-12-28T13:32Z The trial is complete (rounds gh-52300846117, gh-52302166218, gh-52303264126, gh-52304457198): under our compositor, Qt 6, Qt 5 and Electron apps all give their menus, read and pressed over the bus. Qt 6 names its window to the compositor; Qt 5 and Electron come only by the registrar. The table is on the page, kit/t741-dbusmenu 23e47dedc
  - Whole run 52302199675 (e7d9e5a7c): every arm64 job green but unit, red for one line, a test's list that named the launcher's old file; repaired
  - The new whole run is on e30d4ab19, which holds that repair and the page
- 2026-12-28T13:34Z Main e4110f9b4 (the 58th build) is merged into round 2: head 242ee8f06. One conflict, in the list of spaces off the set; both entries are kept
  - Types, the lock check, the translations and the tests of the library, the commands and the launcher pass on the Mac
  - The whole run on e30d4ab19 was minutes old and is replaced by one on this head
- 2026-12-28T13:35Z Told kit-coordinator that round 2 can be taken at 242ee8f06, while its whole run 52305962367 goes on. On the desktop the launcher shows no app commands and no button for the shortcuts yet: they are in the canvas only
- 2026-12-28T13:40Z kit-coordinator takes round 2 (242ee8f06) into the 61st build. The first piece of the menus starts: a number for each menu item, in the framework only, on kit/t741-menu-numbers from main
- 2026-12-28T13:47Z The numbers are written: kit/t741-menu-numbers 67762e2f3, from main e3f59e01f
  - Each menu, submenu, separator and item of a window's published menu bar has a number of its own, and the app runs one by it as its key would
  - Found on the way and repaired first (4eadf81e0): two items of one command whose titles come to the same value, as two titles in Korean or two files of one name do, both ran the first
  - Tests on the Mac: commands 50, react 238, components 213, none failed. Two hosted jobs are running: the core's (gh-52308168014) and the part with real windows and two faults (gh-52308213960)
- 2026-12-28T14:01Z The item numbers are ready to be taken: kit/t741-menu-numbers a69473106. The part commands passes with real windows (gh-52309474027) and fails with a wrong number and without the event; the core's tests pass (gh-52308293153)
  - It has had no whole run, and nothing on x86_64 or macOS
  - The page's build order says so (kit/t741-dbusmenu)
- 2026-12-28T14:05Z Started the compositor's piece of the menus of other makers' apps, on kit/t741-appmenu from kit/joint-62.
  - First half: the interface that Qt apps give a window's menu address to, and that address on the feed of the one piece that asks for it.
  - Second half: how the bar's open menu is handed over.
- 2026-12-28T14:16Z The compositor's piece is written on kit/t741-appmenu, 1476288a6; its hosted jobs run.
  - A piece whose file says app_menus = yes is told on its feed of the front window's menu address and of whose window it is.
  - It says when an item was chosen: the window gets the keyboard and the press, and the piece is told once the app has answered a ping sent after that.
  - First half: 558 unit tests and clippy pass (gh-52312138316, arm64). The behaviour checks and their faults are still running.
- 2026-12-28T14:17Z Round 2's whole run ended green on arm64 and x86_64: 52305962367 on 242ee8f06.
  - x86_64: 6,452 checks passed, none failed, 9 not judged. Those are 4 of sandboxed starts, which the runner does not allow, and 5 of blur timing on a loaded machine; none is of the launcher or the commands.
  - macOS did not run, as no Rust changed.
- 2026-12-28T14:25Z Kit coordinator: on main in the 61st build (31839d883): the commands of the launcher and the list of shortcuts, drawn. No app is asked for its commands yet: that comes with the reading of an app's menus.
- 2026-12-28T14:28Z The compositor's piece (kit/t741-appmenu, d44fa0391): an app in a sandbox is not offered the menus' interface until the owner has ruled on it (D184).
  - Its hosted job passed (gh-52313736480): both renderers, the unit tests (559 passed), and the check was red with the interface offered to a sandbox.
  - The first half's faults are all caught too (gh-52312169890: 5 of 5).
  - Begun beside it: the program that reads the apps' menus (kit/t741-rouge-menus), with the check of whose menu an address leads to.
- 2026-12-28T14:36Z The compositor's piece is ready for the 63rd joint build: kit/t741-appmenu-63, four commits on kit/joint-62-main.
  - Its last job passed (gh-52313052201): 11 steps on both renderers, 0 failed, and 7 of 7 faults caught in the hand-over.
  - Not proven: x86_64, the compositor's whole check, a real Qt app with the final code.
- 2026-12-28T14:40Z Kit coordinator: on main in the 62nd build (1c3552723): each item of a window's menu bar has a number and is run by it. Where an app of another maker keeps its menus is in the 63rd build.
- 2026-12-28T14:40Z The program that reads the apps' menus (kit/t741-rouge-menus, rouge-menus) passes its first full check: 42 cases on a private bus with stand-in apps, 0 failed (gh-52315796492).
  - Whose menu it is comes from the bus: a window that names another program's menu, by its connection or by its name, gets no menu, and that program is not called at all. The same for another running instance of the same sandboxed app.
  - That job is red all the same: clippy was not installed there. Running now: clippy, and 17 faults put in one by one.
  - Before it merges: both outside readings, with the compositor's part.
- 2026-12-28T14:52Z asked: May every app a person installs put its menus in the bar at the top of the screen without asking, or should the person be asked for each app? On 2026-12-28 you said yes to the bar showing the menus of apps that others make. One question is still open, because of another rule of yours: an app that a person installs may do nothing until it is allowed to. Who allows this one: you, once for all apps, or the person, for each app? **An example.** Somebody installs a drawing app with File, Edit, View and Image menus. - **In the bar:** with the drawing app in front, the bar shows its name, then File, Edit, View and Image, as on a Mac. The row of menus inside its window is gone. - **In the launcher:** with the drawing app in front, the person opens the launcher and types "flip". It finds the app's own "Flip Image", under the app's name. **What the app gets from it.** Its words show in two places that belong to the system. A bad app could name a menu item "Restart Computer". It could not restart anything: the app would only hear that the item was chosen. The app's name stands beside its words, in the bar and in the launcher. The app also notices when its menus are opened, and when the launcher is opened while the app is in front. It is not told what the person types in the launcher. **The choices** (1) **Yes for every app, with no question.** Menus are in the same place for every app that has them, from its first start. The price: a bad app can show misleading words there until the person removes it. (A switch in Settings to turn it off for one app can come with this choice too, if you want it.) (2) **Ask the person, once for each app.** At its first start the system asks "May the drawing app show its menus in the bar at the top?". After a no, its menus stay in its window, and the person can change that later in Settings. What it gains: nobody sees an app's words in the bar without having agreed. The price: one more question for every app that has menus, beside those about the camera and the microphone. (3) **No, only the apps that come with the system.** Installed apps keep their menus in their windows, as on Windows, and the launcher finds nothing inside them. What it gains: the bar and the launcher only ever show our own words. The price: menus are at the top for some apps and in the window for others. **Our pick is 1.** The app gets little, and its name stands beside what it shows. **The same in all three** - Some apps have no menus of this kind, many of those written for the Linux desktop GNOME among them. The bar shows only their name. - An app can only put its own menus there. If it tries to pass off another app's menus as its own, the bar shows nothing and the other app is not touched. We have tested this with made-up apps that try, not yet on a finished system. - One exception to your rule that no app may read another app's menus: a few apps ask, when they are installed, to talk to one other app by its name. An app that was given that can also read that app's menus, because both go the same way. Every other app cannot. (1: Yes for every app, with no question; 2: Ask the person, once for each app; 3: No, only the apps that come with the system)
- 2026-12-28T15:19Z rouge-menus (build order 4): 46 of 46 cases, 6 unit tests, clippy clean (gh-52322667570).
  - A call to the registrar no longer waits: it leaves its word, and a program that calls without end holds up nobody else.
  - An app cannot fill the log: each reason is written once.
  - The prompt for both outside readers is with the coordinator. All 23 faults run again (gh-52324475577, gh-52324497718).
- 2026-12-28T15:29Z rouge-menus: 46 of 46 cases, and all 23 faults put in one by one are caught (gh-52324458714, gh-52324475577, gh-52324497718, arm64).
  - Next: the outside readings of it, and meanwhile the framework's export (build order 5) on kit/t741-menu-export.
- 2026-12-28T15:33Z Both outside readings of rouge-menus and of the compositor's part are received and judged. One round of repairs, each with a check that is seen red, before it lands.
- 2026-12-28T15:54Z The compositor's part and rouge-menus after both outside readings, which were received and judged: the repairs are written, and the design page and the README say what is new.
  - rouge-menus builds, its 14 unit tests and clippy pass; the cases against stand-in apps are running, then a fault for each. Heads so far: kit/t741-appmenu-63 at 2fe7f258f, kit/t741-rouge-menus at 3e71909c7.
- 2026-12-28T16:24Z The round of repairs after both readings is on two branches made anew from main: kit/t741-appmenu-65 (043a905e1, the compositor) and kit/t741-rouge-menus-65 (4b64bda3a, the helper with the page).
  - Compositor: 562 unit tests and clippy (gh-52331860507); the two steps on both renderers and nine faults, each caught (gh-52331860526, gh-52331860585, gh-52333837651).
  - Helper: 14 unit tests, clippy, 66 cases (gh-52333854812); the whole check of kit/system twice on the commit before (gh-52331973353, 714 passed each time). Two fault lists are still running.
  - The framework's part, build order 5, has its first draft on kit/t741-menu-export: what a menu says and what changed in it is checked with twelve faults (gh-52334217074).
- 2026-12-28T16:38Z The repairs after the two readings are done and with the coordinator: kit/t741-appmenu-65 (043a905e1) and kit/t741-rouge-menus-65 (4b64bda3a), for the 65th build at the earliest.
  - Compositor: 562 unit tests, its two steps on both renderers, nine faults each caught. Helper: 66 cases, 14 unit tests, 48 faults each caught. All on arm64.
  - The framework's export (build order 5) is written on kit/t741-menu-export: clippy and unit tests pass, its fault lists run now. A trial of the whole path with Qt, Electron and our own app runs beside it.
- 2026-12-28T16:45Z Kit coordinator: the compositor's half of the app menus is accepted for the 65th build. The reader of the menus: both readings received, judged; it is made simpler first, for the 66th.
- 2026-12-28T17:22Z Both outside readings of the registrar were received and judged. It is written anew on kit/t741-rouge-menus-66: one task that takes one message at a time, on a connection of its own; for the 66th build at the earliest.
  - The compositor's half (kit/t741-appmenu-65) joins the 65th build.
  - The framework's export: clippy and all unit tests pass, and 15 faults put in were each caught by its check. One claim that no fault could turn red was taken out of the check.
  - The whole path was tried once with real apps on arm64 (Qt 6, Qt 5, Electron, ours): the menus of the window in front in 1 to 2 ms, and an item that is chosen runs 10 to 40 ms later. Electron with two windows shows none, as designed.
- 2026-12-28T18:15Z The registrar and the framework's export are both with the two outside readers. Their checks pass on arm64 (kit/system whole, twice), and every fault put into them is caught: 26 in the registrar and the desk, 15 in the export.
  - Measured under load: the menu in front and other programs stay quick.
  - Next: what the readings find, then both on top of the 65th, a commit each, for the 66th. Not run yet: x86_64, and a whole run of the export.
- 2026-12-28T18:28Z Both rounds are written and on their branches.
  - The registrar: a connection whose program the bus does not say has its place, and is asked for again.
  - The menus of our own apps: told what is new since they were read, and no window waits for the bus.
  - Both checks passed on x86_64 before that. The cases and faults of the rounds run now.
- 2026-12-28T19:03Z The registrar's round is done and accepted by the coordinator (kit/t741-registrar-66 at f13f6fb1d).
  - The whole check of the system helper passed twice (731 lines), and each of its 32 faults was caught.
  - It lands as one commit once the 65th build is on main.
  - The reader of one menu is moved into the helper's library, on a branch of its own, so that an icon's menu is read by it too (with T2301).
  - The menus of our own apps: repaired, the last faults run.
- 2026-12-28T19:13Z The export of our apps' menus: its round is written and checked (kit/t741-menu-export at 4d18e45af), and reported to the coordinator.
  - The check has 22 lines, one of them new for an app in a sandbox, which gets nothing.
  - 24 faults were caught. A whole run follows on the landing commit.
- 2026-12-28T19:15Z Both outside readings of the menu reader are in and judged; five repairs go to its author. The export of an app's menus is read and accepted, for the 66th.
- 2026-12-28T19:26Z The reader of one menu: both outside readings were received and judged, and the coordinator's five points are written (kit/t741-menu-reader).
  - What an app is told of a menu is now sent to its end, whatever the person does meanwhile.
  - A menu that cannot be read is tried again after the pauses only.
  - Its cases and their faults run.
- 2026-12-28T19:41Z The reader of the apps' menus is read again after its repairs and accepted for the 66th build, with the registrar and our apps' export. Next: the launcher finds the front app's commands, for our own apps first, by the design the owner approved on 2026-12-27.
- 2026-12-28T19:52Z The three commits for the 66th are on kit/t741-menus-66 (a70224aed), cut from the 65th's joint branch: the registrar, the export, the reader's move. Read by kit-coordinator, no further reading.
  - kit/system whole, twice each: arm64 854 PASS, x86_64 854 PASS, 0 FAIL, 0 UNJUDGED (gh-52370958086, gh-52370956784); clippy and unit tests clean (gh-52370957137); the seventeenth fault is caught (gh-52370958103).
  - Still running: the export's parts on arm64 and x86_64. Then one whole kit run with x86_64.
  - Build order 6 has begun on kit/t741-launcher-commands: the launcher finds the commands of the app in front, for our own apps.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). The compositor's half: which program a window's menus belong to. Left: the reader of the apps' menus, for the 66th.
- 2026-12-28T20:01Z Build order 6 is written and pushed (3e01deff2 on kit/t741-launcher-commands): the launcher finds the commands of the app in front, for our own apps
  - Its unit tests and the types pass on the Mac; its own check on a real desktop runs on a hosted runner now.
  - The landing branch's parts for the 66th: our apps' menus 22 of 22, on arm64. Three older parts were red in that hosted job, whose build left out the checks' hooks: they run again with them, beside the tree of the 65th.
- 2026-12-28T20:10Z Measured which window a registered menu is for, with Qt 5.15 and Electron 45 and two to four windows (a trial that does not land; hosted gh-52374808047, 9 stories each)
  - Nobody says it, and no order is always right. The number that the app gives is wrong when windows are shown in another order than they were made, and when one is hidden and shown again.
  - The order in which the menus were last registered was right for Electron in every story, and for Qt 5 where every window has a menu and none is hidden: Qt 5 tells nothing of a window without a menu, and keeps the menu of a hidden one.
  - Nothing guesses yet: an app of several windows shows no menu, as designed. Next: the coordinator reads this.
- 2026-12-28T20:17Z The measurement is read by the coordinator. Nothing guesses: a command for the wrong window can lose somebody's work.
  - One more small trial for Electron, only measuring: whether the menus of an app's windows are the same, and on which window a command then acts.
- 2026-12-28T20:24Z The landing branch for the 66th, a70224aed: the three parts that were red pass twice, 281 checks each time (gh-52374282741), as on the 65th's tree beside it (gh-52374256215). The red job had built the module without the checks' hooks
  - With kit/system on both architectures and our apps' menus green, its one whole run with x86_64 is started.
- 2026-12-28T20:25Z Measured an Electron app with one menu for the whole app and two windows (a trial that does not land; hosted gh-52377690884, Electron 45.8.2)
  - Its two menus are the same, row for row, also after a tick was changed in one of them. Only the items' numbers differ.
  - What is chosen acts on the window in front, whichever window's menu it was chosen in: 8 of 8 presses, and Close closed the one in front.
  - Not judged: Minimize and Close in the menu that Electron gives by itself, where the trial could not tell what became of them.
- 2026-12-28T20:26Z Decided by the coordinator, after the trial with Electron: where all menus of an Electron app are the same, any of them is shown, since a command acts on the window in front.
  - Not for Qt 5, where a command acts on the window that its menu is of. Where the kind cannot be told, an app of several windows shows no menu, as now.
  - The list of shortcuts in the launcher is a piece of its own, after this one.
- 2026-12-28T20:31Z The launcher finds the commands of the app in front on the real desktop, with the Files app too (hosted gh-52376029218: "new" finds New Window, its place and its keys). Its check, its faults and pictures run again after repairs of the check itself
  - The menus' reader has a memory limit of its own, 64 MB: its whole check passes with 12 (gh-52374581265).
  - Next step, agreed with the coordinator: the list of shortcuts in the launcher, as a piece of its own. Each of the two keys goes to its own panel from the other one too, as the owner wants it, so the compositor gets the second key and a word for the launcher.
- 2026-12-28T20:40Z Electron apps with several windows keep their menus in their windows for now, decided by the coordinator after a measurement (hosted gh-52377690884 and gh-52379701265)
  - Tried with Electron 45.8.2 and two windows. Electron says that it has a menu for each window, and does not say which window a menu belongs to.
  - An app with one menu for all its windows sends two equal menus, and an item of either acts on the window in front.
  - An app that makes a menu for each window can send two equal menus too, and there an item acts on its own window, also if that is behind: "Close This" closed the window behind.
  - Nothing that the app sends tells the two kinds apart. An app with one window keeps its menu.
  - What would lift it: a word from the app which window a menu belongs to.
- 2026-12-28T20:49Z A correction to the entry on Electron apps with several windows: they keep their menus in their windows only as long as our desktop does not take the registrar's name, as now
  - Once it does, Qt 5 and Electron apps take the menu out of their windows. With one window it is then in the bar and the launcher; with several it would be nowhere. So this is to be weighed before the name is taken, and it is on the proposal's list of open points.
- 2026-12-28T20:57Z The whole run of the landing branch was red with two lines, both of checks: a count of readings with no room for one more, and the disks' check on real mounts, which took a box without what had been installed in it
  - Repaired in cfa93e990c, with a third case that was red on a slow x86_64 machine. The whole run with x86_64 runs again on it.
  - The launcher's commands: their part passed three times on both processors. The compositor's part of the list of shortcuts passes on both renderers.
- 2026-12-28T21:25Z The landing branch's second whole run was red in one unit test: a component of the menus' test app did not take its props as the rule says. It was red in the first run too, and was missed there
  - Repaired in fd8444b690. Its whole unit suite runs as a hosted job first, then the whole run with x86_64.
  - The list of shortcuts: its check found that Command-Space right after the list showed the list for a moment. The program now says which picture is there, and the compositor waits for that one.
- 2026-12-28T21:27Z The first piece is on the joint tree of the 66th build (fd8444b690): an app's menus are told to the desktop, and read by a program of its own. The launcher shows them with the next piece.
- 2026-12-28T21:46Z The launcher's commands: the first outside reading is received and with the author. Repairs come first, so this part is likely for the 68th build.
- 2026-12-28T21:48Z Both outside readings of the launcher's commands are received and with the author.
- 2026-12-28T22:03Z Order 6 (kit/t741-launcher-commands, 4583318cc1): both outside readings were received and judged, and the repairs are written
  - Rules that come out of it: an app's menus are read once for each opening of the launcher. Its commands go at once when they can run no more, and an app whose name begins with the letters is never left out for a command
  - Hosted jobs run on both processors, then the whole run. It holds the 66th's joint tree
- 2026-12-28T22:08Z Order 6: both readings were received and judged, their repairs are 4583318cc1. The framework's focus fault found with the list of shortcuts is T2486, on its own branch from kit/joint-67
- 2026-12-28T22:37Z Order 6: all its hosted jobs are read and green on both processors: menus.py 99 lines three times (gh-52395053387, gh-52395069467), the launcher's part 19 lines three times (gh-52395084787, gh-52395099538), and 21 faults put in, all caught (gh-52395114572, gh-52395129640)
  - One of these faults made the check stop halfway: it goes on now
  - The whole run with x86_64 is started on 5d6a0f3359
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-28T22:55Z The list of shortcuts (kit/t741-shortcuts-list): its part is green on both processors, 29 lines (gh-52398816448, gh-52396134574), now that T2486 is in it; the compositor's part and its 618 unit tests too (gh-52401533380)
  - Ten of eleven faults put in are caught (gh-52396150393). The one that is not: a list that does not wait for the app's menus. A check with an app that answers a few milliseconds late is written for it, and runs
- 2026-12-28T23:10Z Order 6 (5d6a0f3359): its whole run is read (52400640432). Its own part passes, 19 of 19. Red are five lines of others, which are red on three other branches too, so x86_64 did not start; there it has its hosted jobs. It is joined on kit/joint-68
- 2026-12-28T23:40Z The list of shortcuts is handed in for the 68th: bc8e31ced2 on kit/t741-shortcuts-list
  - The launcher's part passed three times on each processor (gh-52406182071, gh-52406205663), and so did the compositor's steps, its 632 unit tests and clippy (gh-52406230313, gh-52406252296)
  - The one fault that had been missed, a list that does not wait for the app's menus, is caught now on both
- 2026-12-28T23:41Z The list of the shortcuts of the app in front (Command-?) is read by the coordinator and in the 68th's joint tree.
- 2026-12-31T02:13Z answered: option 1 (Yes for every app, with no question); It's only when the app is focused, so the risk is minimal.
- 2026-12-31T02:14Z The owner's answer is recorded as D489: every app shows its menus in the bar and the launcher, with no question
  - nothing to build: the desktop works this way already, and nothing in the system holds an installed app's menus back
  - left for the owner: whether an app's commands stay in the launcher, once used for a while
- 2026-12-31T03:54Z checked: The interface between an app and the desktop is written: what an app says of its commands, when, and what the desktop may ask it to do
- 2026-12-31T03:54Z checked: A design round in the canvas for the list of shortcuts, and one for menu items in the quick launcher, each judged by the owner
- 2026-12-31T03:54Z Everything is built and on main, and nobody is at work on it. It stays open for one word of the owner, after some use: whether an app's commands stay in the launcher
- 2026-12-31T03:54Z assigned: kit-coordinator
