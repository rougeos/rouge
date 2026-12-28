---
id: T609
title: Compositor: know a sandboxed client, so that a protocol can be kept from it
status: done
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-28T01:37Z
---

## Goal

The compositor cannot tell a sandboxed client from one of the person's own session: it does not have the protocol by which a sandbox says, when it connects an app, that the app is sandboxed and which app it is (security-context-v1).

Until it does, every protocol of ours that is offered at all is offered to every app. The first case is the material (T530): whether a sandboxed app may use it is a question for the owner (D184), and either answer but 'every app' needs this.

The work: the protocol in the compositor, so that a client that came through a sandbox is known as such for its whole life, with the app's id the sandbox gave; a rule per global of ours (offered to all, or to the session's own clients only), kept in one table; and the base system's sandbox set up to use it, which is asked of the OS coordinator as a task in its area.

Both outside readers read it before it lands: it is the line between what an app may ask and what it may not.

## Choice

What may every app have by default, sandboxed or not? Six small things it gets today that nobody has ruled on.

Your answer on the blur is settled and being built. While writing down everything the desktop offers an app, the agent found six more that every app already gets and that you have not ruled on (D184: one permission at a time).

(a) Read what was last copied, while its own window has the keyboard. This is how paste works. It also means an app can look at the clipboard without a paste, for example a password you just copied.

(b) Read text that is only selected in another app, never copied. It is what makes a middle click paste, an old Linux habit that the Mac does not have.

(c) Know that fingers rest on the touchpad while the pointer is over its window. It is what lets a finger stop a glide.

(d) Know exactly when its picture reached the screen. Video players use it to keep sound and picture together.

(e) Know the screen's size, resolution and scale. The maker and model are not told.

(f) Choose its own window's cursor, frame and corners.

My pick is to keep all but (b) for every app. With (b), any app can read what you select in another one, and nobody coming from a Mac expects it. For (a), a small notice when an app reads the clipboard and you did not paste could come later, as a task of its own.

1. All but (b): no reading of text that is only selected. A clipboard notice comes later
2. All six, as they are today
3. All but (b), and design the clipboard notice first

Lean: 1

## Answer

- 2026-12-23T12:00Z wrote: a. Is that always how paste works? Is there no standard paste API in linux so that the app doesn't have to know what's in it before a paste is initiated? b. No. c. Sure. d. Sure. e. Sure. f. Maybe, it can be useful for specialty apps like CAD I suppose. But as much as possible let's try to make sure it happens as little as possible (partly through our cursor detection logic).

## Thread

- 2026-12-23T06:55Z agent: How other systems handle it. In short: they let every app blur, and none gives the app the pixels. That is what we do too.
  - macOS: any app can ask for a blur of what is behind its window. The system's own window server draws it.
  - Windows: two materials. Acrylic blurs the live content behind the window. Mica samples only the wallpaper, once, so it cannot tell an app anything about another window. Microsoft gives performance as the reason, not privacy.
  - Android had a real attack, called Pixnapping (October 2025, CVE-2025-48561). A hostile app opened a victim app, stacked blurs over chosen pixels, and read those pixels from how long each frame took. Google limited how many blurs an app can ask for; the researchers got around that, and a second fix was announced for December 2025. I did not find whether it closed the hole.
  - What this means for us, in my reading:
  - The Android attack needs an app to place its own window over a chosen point of another app's. On our desktop an app cannot place its window or know where it is.
  - What is left is what you accepted: an app can tell when something behind it changes.
  - I add one condition to the design: the time a blur takes must not show in the frame times an app is told. Limiting the number of blurs alone did not hold on Android.
  - Nothing for you to do.

## Done when

- [x] A short design read by the coordinator: the protocol, the table of globals with each one's rule, and what the base system's sandbox must do
- [x] A client connected through a sandbox is known as sandboxed, with its app id; a check with a stand-in sandbox
- [x] Each global of ours follows its rule; a check that a sandboxed client does not see a global kept from it
- [x] Both outside readers have read it
- [x] The base system's side is asked as a task in area os, and checked in the image

## Log

- 2026-12-23T03:33Z asked: May a sandboxed app use the blur behind its window (the material)? The compositor's half of the blur landed on main today (T530). A window asks for the material on a region of its own surface; the compositor blurs what is behind it and tells the app one thing only: whether the blur is offered. The app never gets the pixels. One thing leaks all the same, and both outside readers named it: the compositor blurs again only when what is behind the material changes, so an app with a translucent window can tell from the timing of its frames when something behind its own window changes, and roughly where. Not what. For example, typing in a window that sits behind it shows as a change at each key press: the rhythm of the typing, not the keys. For an app of the person's own session, the coordinator accepted this. For a sandboxed app it is something every app would get by default, and what a sandboxed app gets by default is yours to rule, one permission at a time (D184). The OS coordinator raised it. Today the compositor cannot tell a sandboxed app apart (this task), no app uses the material yet, and the image is not in anyone's hands, so nothing is exposed while you decide. (1: Not for sandboxed apps for now: they are told the blur is not offered and draw their chrome opaque, once the compositor can tell them apart (this task, built next); 2: Yes, every app may use it, sandboxed included; the timing limit is accepted; 3: Only on the person's yes: a permission an app asks for, like sound recording)
- 2026-12-23T03:34Z The coordinator, 2026-12-23, facts for the design.
  - The OS coordinator: the base system's sandbox uses the security-context protocol by itself when a compositor offers it (not yet seen against ours; it verifies in the image when the global exists). If it holds, the base side is a test and no code.
  - Its request: the table covers every global the compositor offers, not only ours.
  - The list today, read from the source on main: kept to the shell's own processes are the layer shell and the painter protocol; offered to every client are the core, xdg-shell, the two decoration protocols, dmabuf, viewporter, fractional scale, presentation time, cursor shape, pointer gestures, the data device and primary selection, the window shape and the material; nothing that reads the screen or injects input is offered to anyone.
- 2026-12-23T03:34Z The OS coordinator, 2026-12-23: the image's graphics test will read the registry from inside a sandbox and compare it with a list kept in the repository, each global with who ruled on it (its task T611). A global the compositor adds later fails that test until it is ruled and listed, so each new global is told to the OS coordinator with its commit.
- 2026-12-23T03:42Z reworded: May a sandboxed app that is not one of ours use the blur behind its window (the material)? The compositor's half of the blur landed on main today (T530). A window asks for the material on a region of its own surface; the compositor blurs what is behind it and tells the app one thing only: whether the blur is offered. The app never gets the pixels. One thing leaks all the same, and both outside readers named it: the compositor blurs again only when what is behind the material changes, so an app with a translucent window can tell from the timing of its frames when something behind its own window changes, and roughly where. Not what. For example, typing in a window that sits behind it shows as a change at each key press: the rhythm of the typing, not the keys. For our own apps the coordinator accepted this: you asked for the blur on their chrome first of all. Our core apps are sandboxed too (D191), so the line is not sandboxed or not, it is ours or someone else's. For someone else's app it is something every app would get by default, and what an app gets by default is yours to rule, one permission at a time (D184). The OS coordinator raised it. Today the compositor cannot tell which app a client is (this task), no app but ours will use the material, and the image is not in anyone's hands, so nothing is exposed while you decide. A correction, 2026-12-23: the first wording of this question said 'sandboxed apps' and missed that our own apps are sandboxed as well. Whatever you answer, our own apps keep the blur. (1: Not for other people's apps for now: they are told the blur is not offered and draw their chrome opaque, once the compositor can tell apps apart (this task, built next); 2: Yes, every app may use it; the timing limit is accepted; 3: Only on the person's yes: a permission an app asks for, like sound recording)
- 2026-12-23T03:43Z The OS coordinator, 2026-12-23, facts for the design.
  - Three kinds of client reach the compositor: programs of the image (the desktop's pieces, Settings, Files: no security context at all), our own Flatpaks (a context, an id under our namespace), and everyone else's Flatpaks.
  - An app installed into an account can carry an id under our namespace today: nothing of the base refuses it. That gap is its task T527. Its start-time half (an app under a reserved id that is not from the image's read-only installation is refused at start) can be built before the store exists, and the OS coordinator moves it up to go with this task once this design is read.
  - So the compositor trusts the id only once that half is in, and builds no second mark of its own.
  - A client with no context is 'unsandboxed', not 'ours': a program of the image, but also anything a person runs from a terminal or a container that reaches the socket. The table says so.
  - The coordinator's rule from this: a rule 'ours only' on any global is not switched on before T527's half is in the image, so that none of our own Flatpak apps loses the blur in between.
- 2026-12-23T06:48Z answered: option 2 (Yes, every app may use it; the timing limit is accepted); I want every app to be able to support blurring. How do other OSes handle this risk?
- 2026-12-23T06:55Z The owner's answer, 2026-12-23: every app may use the blur, the timing limit is accepted, and "I want every app to be able to support blurring."
  - So the material needs no rule of its own in the table, and this task no longer holds anything back for it. The task stays for the other globals.
  - Added to the design: the time a blur takes must not show in the frame times an app is told (the lesson of Android's Pixnapping, CVE-2025-48561, where a limit on the number of blurs was got around).
  - Sources: thehackernews.com and theregister.com, October 2025; Microsoft's pages on Mica and on system backdrops.
- 2026-12-23T09:03Z assigned: t369-scroll
- 2026-12-23T09:03Z started
- 2026-12-23T09:03Z Started with its design, 2026-12-23. No code before the coordinator has read a page.
  - The owner has answered: every app may use the blur. So the table's first use is another one: what the session's own pieces may ask that an app may not.
  - One condition from the owner's question on other systems: the time a blur takes must not show in the frame times an app is told.
- 2026-12-23T09:08Z The design is written, for the coordinator to read: desktop/compositor/docs/proposals/security-context.md on kit/t609-security-context. No code, nothing run.
  - Three kinds of client: the shell's pieces, apps that came through a sandbox, and everything else, which counts as the person (D183). A context only takes rights away.
  - The table lists every global of today with its rule, who ruled and whether the library takes a filter. Six points have no ruling of the owner's; they are listed as questions, with no answer proposed.
  - Frame times: today the frame callback goes out after the draw, so with the CPU painter it tells the whole length of a blur. The design sends it before the draw.
  - Flatpak 1.18.6 passes the app's id by itself when the protocol is offered. Without it, it silently gives the app the ordinary socket. Read in its public source, not seen in the image; the task's text for area os is in the page.
- 2026-12-23T09:10Z asked: What may every app have by default, sandboxed or not? Six small things it gets today that nobody has ruled on. Your answer on the blur is settled and being built. While writing down everything the desktop offers an app, the agent found six more that every app already gets and that you have not ruled on (D184: one permission at a time). (a) Read what was last copied, while its own window has the keyboard. This is how paste works. It also means an app can look at the clipboard without a paste, for example a password you just copied. (b) Read text that is only selected in another app, never copied. It is what makes a middle click paste, an old Linux habit that the Mac does not have. (c) Know that fingers rest on the touchpad while the pointer is over its window. It is what lets a finger stop a glide. (d) Know exactly when its picture reached the screen. Video players use it to keep sound and picture together. (e) Know the screen's size, resolution and scale. The maker and model are not told. (f) Choose its own window's cursor, frame and corners. My pick is to keep all but (b) for every app. With (b), any app can read what you select in another one, and nobody coming from a Mac expects it. For (a), a small notice when an app reads the clipboard and you did not paste could come later, as a task of its own. (1: All but (b): no reading of text that is only selected. A clipboard notice comes later; 2: All six, as they are today; 3: All but (b), and design the clipboard notice first)
- 2026-12-23T09:15Z The coordinator has read the design. Its rulings on the frame times are written into the page (branch kit/t609-security-context).
  - Now, on a branch of its own (kit/t609-listener): the compositor's own source for its Wayland socket, with a limit on descriptors, a reserve for the desktop's pieces and a share of connections for each process. The security contexts' sockets will use the same source.
  - Then the protocol, then the table of globals.
- 2026-12-23T09:47Z Branch kit/t609-listener, three commits (head 686c9bb11), waits for its job on the build machine:
  - the compositor takes connections with its own source; its limit on descriptors is raised, a few are kept for the desktop's own pieces, and a process has 128 connections at most;
  - when descriptors run short, the process whose buffers hold the most is disconnected and told why.
  - Two new steps of the headless check, connections and buffers_held: both renderers, five runs at 2 processors and five at 4 on the arm64 build machine, all pass. Buffers from the graphics card are not offered headless, so their count is read and not run.
- 2026-12-23T09:58Z The listener's job passed at 686c9bb11: the two new steps at 2 and at 4 processors, three runs each, and the 14 steps that connect clients or start pieces, both renderers. Unit tests 162 of 162.
  - Written since, on kit/t609-security-context at f7e723f1f:
  - a client that comes through a sandbox's socket is known as that app for the whole connection, whatever its window claims (src/sandbox.rs);
  - one list says who is offered each global (src/globals.rs). Nothing offered today is taken from anyone until the owner has answered; only the security context's own global is kept from apps, as the protocol demands;
  - a new step of the check, sandboxed, with a stand-in for the sandbox.
  - Not checked yet: Flatpak itself, in the image. Both outside readers read it before it merges.
- 2026-12-23T10:06Z On kit/t609-security-context at 0d88b7552, after the coordinator's reading:
  - an app's share of connections, and what its buffers hold, count by the sandbox's name and the app's id, over all its sandboxes; with no id, each sandbox is one of its own;
  - one app has at most 256 sandboxes listened to, of 1,024 in all.
  - Checked on the arm64 build machine: the steps connections, buffers_held and sandboxed, three runs at 2 processors and three at 4, both renderers, 0 failed; unit tests 166 of 166.
  - The outside readers' prompt is written and with the coordinator. The remote job on the earlier commit is still waiting for its place.
- 2026-12-23T10:10Z Pushed 0ba70eb91 on kit/t609-security-context: main merged in, and one function (clients::key_of) that says what a client is counted as, for T511 to use as well. The three steps pass on both renderers on the arm64 build machine; unit tests 174 of 174.
  - The remote job that was waiting is stopped, by the coordinator's word: the hosted desktop workflow runs on this head instead. Both outside readers are at work.
- 2026-12-23T10:15Z Both outside readers have read the part that knows a sandboxed app. Two findings matter for people: two instances of one app were told apart wrongly, and a sandbox's socket could be left behind.
  - Both are being fixed, with a check each. The rest is small and listed for the agent.
  - The first part (connections and descriptors) is on main; main's own compositor run on it is green.
- 2026-12-23T10:41Z Both outside readers have answered, and the coordinator ruled on each point. Pushed f84f623e8 on kit/t609-security-context:
  - each connection keeps the instance it came through; only the app's share is counted together;
  - a sandbox's socket is asked for one connection at a time, and let go when it is shut down;
  - a sandbox's end must be a pipe's (either end, Flatpak gives the writing one) or a connected socket;
  - ids are printable ASCII with no space;
  - the buffers of one pool count as one descriptor, and a buffer that only a surface still holds is counted.
  - Each has a check, which fails on the code before. The three steps pass at 2 and at 4 processors on both renderers; unit tests 178 of 178.
- 2026-12-23T11:35Z Part 2 is on main (a793d4b40): a sandboxed app is known by its security context, and one table says what each kind of client is offered. The full run and the compositor's run are green on both architectures.
  - Open: the owner's answer on what every app may have by default, and the frame callbacks.
- 2026-12-23T12:00Z answered: a. Is that always how paste works? Is there no standard paste API in linux so that the app doesn't have to know what's in it before a paste is initiated? b. No. c. Sure. d. Sure. e. Sure. f. Maybe, it can be useful for specialty apps like CAD I suppose. But as much as possible let's try to make sure it happens as little as possible (partly through our cursor detection logic).
- 2026-12-23T12:01Z The owner's rulings on the six (12:00Z):
  - (a) a question back, answered below and carried on in a task of its own.
  - (b) No: text that is only selected is not given to any app.
  - (c), (d), (e) yes, for every app.
  - (f) kept, "as little as possible": a cursor of an app's own stays allowed, for apps such as CAD, and every one that we recognize is drawn as ours.
  - On (a), from the protocol's public documentation: when its window comes to the front, an app is told what kinds of thing were copied (text, a picture), not the contents. It gets the contents when it asks. Nothing in the protocol ties the asking to a paste, and Linux has no standard call for a paste. The system's clipboard portal is for remote control and is no answer to it.
  - Apple describes asking the person first when an app reads what was copied without a paste (its documentation names macOS 15.4). A paste the person starts is always let through. Reports say that it is not on by default yet.
- 2026-12-23T12:21Z Pushed kit/t609-callbacks, on today's main, two commits, each on its own:
  - a1561c511: a client's frame callback goes out when a frame begins, not after it is drawn. Bench on the headless screen, 60 Hz, an arm64 build machine, two runs each; the full table is in the compositor's README.
  - Where the compositor draws for 8 ms and the client for 10, refreshes missed of 300 go from 133 and 136 to 0 and 0; at 3 and 14 ms from 90 and 87 to 2 and 6.
  - What it costs: a client that draws all the time, and fast, sees a press later by about what our drawing takes (39 to 45 ms where we draw for 3 ms). A window at rest is not changed.
  - The second commit: there is no primary selection any more, by the owner's answer (b). No client is offered it, the shell included, and there is no data-control protocol. Copy and paste are now checked both ways, between a program of the person's and a sandboxed app.
  - Checked: the steps layer_first, callback_times, stage1, scrolling and sandboxed on both renderers, 0 failed; unit tests 178 of 178; clippy clean.
  - Not checked: our own apps with the earlier callback. Only the workflow does that, and it needs the coordinator's word.
- 2026-12-23T13:18Z Merged T511's first step (5c45b4de0) into kit/t609-callbacks: both changes kept in the four files they share. The whole headless check runs on it now; it is pushed when that is read.
- 2026-12-23T13:54Z The owner's rulings on (b) to (f) are D240 on main, with those on the blur and on coming forward. (a) stays open as T781.
- 2026-12-23T13:58Z Main merged into kit/t609-callbacks, with T511's first step and T764's idle notice; pushed as 8ea98a42b.
  - Clippy, 200 unit tests and the six steps the changes share pass on both renderers (arm64).
  - The whole check ran before T764 was in: all of pixman, and gles up to focus_after_menu. Eight lines failed on a busy machine: six frame times, the spinner's rate, and a painter restart given 0.3 s.
  - The hosted desktop run judges those and the rest of gles.
- 2026-12-23T14:12Z Joined with T683 (its timer for the frame callbacks): kit/t609-callbacks is at 5920ca965, one comment away from 8ea98a42b.
  - Desktop run 51350387350 on 8ea98a42b: 3,061 lines passed, none failed or unjudged, on both renderers. The eight lines that had failed on a busy machine pass there.
  - T683's lines and the steps around them pass on the joined tree (arm64).
- 2026-12-23T16:32Z checked: A short design read by the coordinator: the protocol, the table of globals with each one's rule, and what the base system's sandbox must do
- 2026-12-23T16:32Z checked: A client connected through a sandbox is known as sandboxed, with its app id; a check with a stand-in sandbox
- 2026-12-23T16:32Z checked: Each global of ours follows its rule; a check that a sandboxed client does not see a global kept from it
- 2026-12-23T16:32Z checked: Both outside readers have read it
- 2026-12-28T01:37Z checked: The base system's side is asked as a task in area os, and checked in the image
- 2026-12-28T01:37Z done

## Result

On main. The base's part is there too: every image build holds the list of what the compositor offers (os/tests/offered-globals) against the running image, with an app in a sandbox among those that look.
