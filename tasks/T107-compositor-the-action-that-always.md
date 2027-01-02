---
id: T107
title: Compositor: the action that always returns to the desktop (D84)
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-18
updated: 2026-12-31T22:41Z
waiting: the owner
preview: page Back to the desktop
---

## Goal

D84 (owner, 2026-12-17): "I want a consistent way that users can use to always go back to the desktop. An app should never be allowed to fully steal full screen and be unresponsive.

In the same way that on the iPad the home gesture ALWAYS works, I want to guarantee to users that they can NEVER get stuck in an app."

The compositor handles one reserved action before any app sees input:
- no app can bind, receive or inhibit it;
- it releases full screen, a hidden or locked pointer and a keyboard grab;
- it works when the app in front is frozen, and while an app reads input devices itself (D173).

What exists: an interim way out for developers. A press with Control and Command held takes the window under the pointer out of full screen, and no app sees that press (T263). It is removed when the reserved action comes.

What it waits for: which action it is, on a keyboard, a touchpad and a touch screen (Q99). The OS coordinator puts that to the owner (T114).

## Thread

- 2026-12-31T22:41Z agent, iteration 1: The way back to the desktop, filmed: Command-Escape, or a swipe up with three or four fingers. The windows slide away, and the same again brings them back.
  - Seven short films. You can play them at half or a tenth of the speed, and frame by frame.
  - Look first at the movement: is it right that each window leaves past its nearer side, in about 0.4 seconds, and comes back in about 0.3?
  - Then at the second film, with an app in full screen: it slides over the menu bar and the dock.
  - One question, about what brings the windows back besides the key. As built: when you press an app in the dock, or open a window another way, all windows come back with that one in front. An app cannot do it by itself. The other way: only that window comes, and the rest stay away. I would keep it as built, so that nothing seems lost.
  - The films are made on a test machine with sample data. It has not run on real hardware yet.

## Done when

- [x] Q99 is answered by the owner, through the OS coordinator (T114): the action on a keyboard, a touchpad and a touch screen, and what it shows.
- [ ] In the compositor: the action works over a full-screen app with the pointer locked and hidden and the keyboard grabbed, and over an app that has stopped responding; a check holds each case.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z The owner, 2026-12-17, of the guiding principles: "Actually yeah, all of these are meant more for the OS coordinator."
  - The principle, its open question and the design put to the owner go to the OS coordinator (T114).
  - This task is narrowed to what is built in the compositor, the shell and the app framework, following that design; its first Done-when item (the design or proposal put to the owner) moves to T114.
- 2026-12-18T02:43Z From the OS coordinator (D173, the owner's answers on how the guarantees are kept, 2026-12-18): an app may open a device directly when it asked for that permission and the user allowed it.
  - For this task: the way back to the desktop must hold while an app reads input devices itself (T107), and the indicator's list comes from a base-system monitor that also watches the devices, not only from PipeWire;
  - screen recording and location get the same indicator (T110).
- 2026-12-23T19:35Z reworded the goal; it was:
  - D84 (owner, 2026-12-17): "I want a consistent way that users can use to always go back to the desktop. An app should never be allowed to fully steal full screen and be unresponsive.
  - In the same way that on the iPad the home gesture ALWAYS works, I want to guarantee to users that they can NEVER get stuck in an app."
  - The compositor handles one reserved action before any app sees input;
  - no app can bind, receive or inhibit it;
  - it releases full screen, a hidden or locked pointer and a keyboard grab;
  - it works when the app in front is frozen.
  - First a proposal for what the action is (Q99), from what other systems reserve and what games, remote desktops and virtual machines need.
  - For when the shell's compositor is built (D66); the proposal can come earlier.
- 2026-12-23T19:35Z reworded item 1 of 'Done when'; it was: A proposal for the action on a keyboard, a touchpad and a touch screen, and what it shows, put to the owner (Q99).
- 2026-12-31T09:19Z checked: Q99 is answered by the owner, through the OS coordinator (T114): the action on a keyboard, a touchpad and a touch screen, and what it shows.
- 2026-12-31T09:19Z From the OS coordinator: the owner has answered, 2026-12-31 (D575). The action is Command-Escape, or a swipe up with three or four fingers on a touchpad. Nothing waits for the owner here any more.
  - The app in front leaves full screen and lets go of the pointer and the keyboard. The windows slide away, and the wallpaper, the menu bar and the dock are seen. The same again brings the windows back. Nothing is closed.
  - The desktop itself is shown, not an overview of the windows. If an overview comes later (T801, T629), it needs another gesture or has to share this one.
  - Still open: a touch screen.
- 2026-12-31T09:20Z assigned: kit-coordinator
- 2026-12-31T09:20Z Taken into the plan by the coordinator: the next compositor piece after T2879, which changes the same files; for the 87th desktop build, or the 86th if it is ready in time.
  - First the action itself, with the checks of this task: over a full-screen app with the pointer locked and the keyboard grabbed, over an app that takes all shortcuts, and over one that has stopped answering.
  - How the windows slide away and come back is shown to the owner before it is final, as every movement is.
  - The developers' way out (Control and Command with a press) goes in the same change.
- 2026-12-31T09:20Z Settled with the OS coordinator:
  - Over the locked screen and the sign-in screen the action does nothing.
  - A question of the system (a permission, a password) stays in front and unanswered while the windows slide away, and nothing typed in it is sent.
  - A dialog of an app's window, open and save too, goes away with its window and comes back with it, unanswered.
  - The Escape of Command-Escape reaches no window and no question, neither its press nor its release, also when Command is let go first: Escape alone means Cancel there. This gets a check of its own.
- 2026-12-31T15:49Z started
- 2026-12-31T15:49Z Work begins on kit/t107-way-back, from the 87th build: first a page on where the action is taken and what ends it, read by the coordinator, then the building. The movement is shown to the owner before it is final.
- 2026-12-31T15:52Z The page before building is on kit/t107-way-back (desktop/compositor/docs/proposals/way-back.md): where the action is taken, what it keeps, what ends the shown desktop (a proposal), the changes and the checks. No product code yet; waiting for the coordinator to read it.
- 2026-12-31T15:52Z The coordinator accepted the page with answers. Building step one: the action, the movement and its checks.
- 2026-12-31T15:53Z The page (desktop/compositor/docs/proposals/way-back.md, 3b1ab43003) is read and accepted by the coordinator; building begins.
  - Every screen shows the desktop at once. A full-screen app keeps its mode while it is away, so that the same action brings it back as it was; its app is told only that it is not seen.
  - Changed from the page: a slow or hung typing method must not hold the action back.
  - What ends the shown desktop, besides the action itself, is a proposal that the owner sees together with the movement.
  - The developers' press with Control and Command goes in a second step (D202).
- 2026-12-31T16:30Z Step one is built and pushed: Command-Escape and the swipe up, the movement, and its step file. First hosted runs on both renderers: most lines pass; fixing the rest of the check. Key to first moved frame: 13 to 17 ms live, 12 to 14 ms over a stopped full-screen app.
- 2026-12-31T17:35Z Step one is green on both renderers at a0d219e4e2 (hosted runs, not a whole desktop run): step way_back 61 pass, 0 fail, 44 s each.
  - Key to first moved frame: 12 to 16 ms live, 10 to 12 ms over a stopped full-screen app. With a stopped typing method: 1 ms.
  - Each mechanism taken out turns the step red. X11 full screen with a grabbed keyboard passes, red without the key.
  - Unit tests 832 pass, clippy clean, plain-check 14 pass.
  - Movement filmed off screen (out, back, turned midway, reduced motion) and looked at.
  - Next: step two, the Control-Command press goes.
- 2026-12-31T17:37Z Step one read by the coordinator, with the frames of the movement (kit/t107-way-back a0d219e4e2): Command-Escape and a swipe up show the desktop and bring the windows back.
  - Two small gaps go back to the agent: a window minimized during the way back could keep its shift, and one that opens during the slide is seen standing until the slide ends.
  - Step two, taking the old Control-Command press out, goes on in the same branch. Meant for build 88; the owner sees the movement as a film first.
- 2026-12-31T18:42Z Step two is built: the Control-Command press is gone, the checks take out by their own command. The two gaps (a slide that stayed, a window that came during the slide) were shown red and repaired. kit/joint-87 is merged in (0d9e637b69); unit tests 833 pass, clippy and plain-check green. Whole desktop run on arm64 started.
- 2026-12-31T19:17Z Whole desktop run on arm64 at 6d12d337e0: all green but one check in part 2 (gles, memory shares, T109: a timing of who is ended first, nothing this branch touches; the same part passed in the run before). Rerunning that job alone.
- 2026-12-31T19:27Z Whole desktop run on arm64 at 6d12d337e0 is green (part 2 on its second attempt). The run with x86_64 too is started.
- 2026-12-31T19:42Z Whole desktop run with x86_64 at 6d12d337e0: all x86_64 parts green. One arm64 check failed once (part 3, T426, what is told about another app's session; green on the same head in the run before). Rerunning that job alone.
- 2026-12-31T19:51Z Step two is done and the branch is at 6d12d337e0. Whole desktop run of that head, arm64 and x86_64: green (run 53025231298; one arm64 part on its second attempt). No film with real-looking apps: no step of the compositor's check has a desk with the real menu bar and dock.
- 2026-12-31T19:52Z Step two is read by the coordinator and accepted for build 88 (6d12d337e0): the developers' press with Control and Command is gone, and both gaps of step one are repaired, each shown red first. Whole desktop run 53025231298 green on both processors; two checks of other parts (T426, T109) were red once and green on a rerun.
  - Next: a film with real apps, the menu bar and the dock, for the owner to judge the movement before it lands.
- 2026-12-31T19:55Z Film for the owner: started. A desk with the real menu bar, dock and four apps is being set up on a hosted runner, on a branch of its own (kit/t107-film) that never lands.
- 2026-12-31T20:10Z Film: the desk works on a hosted runner and take 1 is filmed. Seen in it: the windows' three round buttons do not slide with their windows; they stay at the old places until the movement ends, and are there at once on the way back. The other takes are being filmed.
- 2026-12-31T20:56Z Film made: seven takes and a still sheet of take 1, on a desk with the real menu bar, dock and four apps; nothing is posted yet, the coordinator looks first.
  - Seen: the movement's timing is the spring's (out 0.4 s to 99%, back 0.3 s, then a tail under a point).
  - The windows' round buttons do not slide with their windows (they are placed by the window's resting place, not where it is drawn: decorations.rs, content_rect). To mend before the owner sees it, or to say so with the film.
  - Over a full screen app the menu bar and the dock are there at once at the key, not with the movement.
- 2026-12-31T22:08Z Two faults from the film are repaired on kit/t107-way-back.
  - A sliding window left its frame's three buttons and title behind: the bar was placed from the resting place. All that is drawn now goes by the drawn place (809e22aff2).
  - A full screen window had the bar and dock over it from the key on: it was no longer the front window for drawing. It now slides above them, and a hiding dock is not sent away before it is covered (e1fc8d5b1c).
  - way_back checks, mid-slide pictures: 84 pass, 0 fail on each renderer; with the old source 5 fail on each.
  - Next: unit tests, clippy, plain-check, then the takes are filmed again (running).
- 2026-12-31T22:40Z The repair is checked and filmed.
  - way_back: 84 pass, 0 fail on each renderer at f6a1a97e4e. With the old hiding rule alone, one check fails (the dock that hides).
  - Unit tests 833 pass, 1 ignored; clippy clean; plain-check 14 pass; notices PASS.
  - All takes filmed again with the repair: no piece of a window left behind, a full screen window slides over the bar and dock and uncovers them, no jump seen.
  - Seen still: on the way back the menu bar already shows the full screen app's own items on the part not yet covered (its ground stays black).
- 2026-12-31T22:41Z preview: page Back to the desktop
- 2026-12-31T22:41Z Repairs read by the coordinator and accepted (f6a1a97e4e); all seven films looked at. The page is private and with the owner. T107 joins build 88 after the owner's word.
