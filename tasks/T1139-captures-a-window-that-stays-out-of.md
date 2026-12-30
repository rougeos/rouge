---
id: T1139
title: Captures: a window that stays out of recordings, screenshots and kept pictures
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-30T04:37Z
parent: T426
priority: high
---

## Goal

The owner, 2026-12-24, on the pictures kept of windows for a restart (T426): "For private windows: is there a mechanism on linux to exclude some surfaces from screenshots like it exists on mac? Let's do some research on that."

First reading, 2026-12-24 (public pages; what was not read is said):

- **Linux has no agreed way for an app to ask.** A Wayland proposal exists (`ext-surface-capture-control`, wayland-protocols merge request 450) and two projects describe it as not merged. The proposal itself was not read: its site turns automated readers away.
- **KDE** has a mark on a window since Plasma 6.6. The person sets it from the title bar's menu; a window rule came later. The window is left out of the recording.
- **niri** has a rule in its settings file: a black rectangle in recordings only, or in every capture. Its own interactive screenshot still shows the window.
- **Hyprland** has a similar rule, which draws black rectangles.
- **GNOME** has nothing, by what others' pages say.
- **macOS** had `sharingType = .none`. Apple's page now calls it "a legacy constant that macOS no longer uses", and an Electron maintainer says the newer capture interface ignores it on purpose.
- **Windows** has one that works: the window does not appear in a capture at all.
- **Electron**'s call for it covers macOS and Windows, not Linux.
- **Browsers:** no page was found that says a browser marks its private windows on any desktop system.

So another maker's app cannot tell us today that a window is private. Our own apps can, with a word of ours; T426's page already plans it.

What is wanted: one word, "not in captures", heeded by recordings, screen sharing, screenshots and the pictures kept for a restart, and the ways a window gets it.

## Choice

Your answer is in the design: pictures for all but browsers and password managers, taken only as the computer shuts down or restarts, and cleared at the next start. After a sign-out, a crash or a power cut there are none, and windows come back behind the gray frame.

Your questions:

Snapshots: yes, a folder can stay out, and the one we use already does. The pictures go to your cache folder, which is a btrfs subvolume of its own. A snapshot shows it empty, and the backup is made from snapshots. No app can read that folder.

A way for apps to say no, for these pictures: an agreed public protocol is enough. An app names the windows it wants back, and a window it does not name gets no picture. We tried Firefox 162 on our compositor: it uses that protocol already, but names its private windows too, though it never brings them back. If Firefox left them out, that would be its no.

A way for apps to say no, for screenshots, recordings and shared screens: there is a public Wayland proposal, open since October 2025. It is neither agreed nor listed as experimental today. I could not read where its discussion stands.

Our own protocol, to bring upstream later: yes, we can. A new one goes in as experimental after two weeks of review. To be agreed it needs two member projects, one open app that uses it and one open desktop that answers. We would have the app and the desktop.

My pick is a word of our own now, for our own apps only, in the same shape as the public proposal. When it works here, we join the public discussion with what we learned, and ask Firefox's makers to leave private windows out. Nobody has been written to so far.

The cost is two ways to say the same thing until the public one is agreed. For other makers' browsers, a screenshot or recording still shows a private window until they use it, unless you hide the window yourself from its menu.

How do we go on?

1. Our own word now, and ask both once it works here
2. Our own word now, and write to nobody yet
3. Wait until the public one is agreed
4. Explain more

Lean: 1

## Answer

- 2026-12-30T02:54Z option 1: Our own word now, and ask both once it works here; And so by default we take screenshots of everything else. I think it's fine as long as we are very strict about deleting these images as soon as they're not needed anymore, and never letting any other app see them.

## Thread

- 2026-12-30T02:57Z agent: Thank you. Your two rules for the pictures are written down as part of the decision: each is deleted the moment it is not needed, and no other app ever sees one. The design counted on the sandbox for the second, which does not cover a program that you run outside of it, for instance from a terminal. So that is being closed before any picture is kept (T2695). The word for our own apps and password fields is being built now (T2694). When it works, I show you the text for the public discussion and for Firefox's makers before anything is sent.

## Done when

- [x] Measured on our compositor: what a private window of Firefox and of Chromium says of itself (app id, title, any other word) against an ordinary one, from its first frame, in a second language too; and whether each comes back when the browser is started again
- [x] A page of at most two screens: who can set the mark (our apps, other makers' apps, the person), what a capture shows in the window's place, what the person's own screenshot does, and how the public proposal would fit once it is agreed
- [x] The owner has chosen, and T426's page and T065 say the same

## Log

- 2026-12-24T01:14Z started
- 2026-12-24T01:14Z Measured on our compositor, in the Linux machine: Firefox 162 and Chromium 159, an ordinary and a private window of each, in English and in German.
  - The app id is the same for both kinds of window: firefox, and chromium-browser. Neither browser sends any other word.
  - Firefox says it in the title only, and late:
  - Its first title is "Mozilla Firefox", as for an ordinary window, and the first picture comes with it.
  - Then the title becomes "Mozilla Firefox Private Browsing", and with a page "A page — Mozilla Firefox Private Browsing". In German it is "Mozilla Firefox Privater Modus".
  - Chromium does not say it once a page is open:
  - An empty private window is titled "New Incognito Tab - Chromium", in German "Neuer Inkognitotab - Chromium".
  - With a page it is "A page - Chromium", exactly as in an ordinary window. Nothing then tells the two apart.
  - So a rule by title would need a list of words for each language for Firefox, would miss the first picture, and would miss nearly every private window of Chromium.
  - Neither brings a private window back. After an ordinary quit, only the ordinary window returned, with its page. After the browser was killed, Firefox again brought back the ordinary one, and Chromium opened a new empty window.
  - Not looked at: an icon. Chromium can send one where the desktop takes them; ours does not offer that word yet, and nobody has seen whether a private window's would differ.
- 2026-12-24T01:14Z checked: Measured on our compositor: what a private window of Firefox and of Chromium says of itself (app id, title, any other word) against an ordinary one, from its first frame, in a second language too; and whether each comes back when the browser is started again
- 2026-12-24T01:14Z One word more exactly: Firefox was quit from the keyboard. Chromium did not take the quit keys in the trial, so it was ended by the signal a program gets at a logout, and started again.
- 2026-12-24T01:30Z The page for items 2 and 3 is written, for the kit coordinator to read: `kit/docs/proposals/hidden-from-captures.md`, on `kit/t1139-captures` at f28abb557. Only text; nothing is built.
  - One mark for a window, kept by the compositor. Our apps set it, a password field of ours sets it for itself, the person sets it on any window, and other makers' apps can once the public protocol is agreed.
  - A capture shows a flat shape in the window's place. Left out, the window would uncover what lies behind it.
  - The person's own screenshot of one window that they pick shows the window as it is.
  - For the pictures kept for a restart (T426), the page gives three answers and recommends the third: a picture, but the gray frame alone for browsers and password managers.
  - The public proposal (ext-surface-capture-control) was read in its own text: open since October 2025, not merged. Its region to leave out fits our mark; it does not say what is shown instead.
  - Next: the owner's question, once the coordinator has read the page. Then T426's page and T065 are brought into line.
- 2026-12-24T01:31Z checked: A page of at most two screens: who can set the mark (our apps, other makers' apps, the person), what a capture shows in the window's place, what the person's own screenshot does, and how the public proposal would fit once it is agreed
- 2026-12-24T01:38Z asked: After a restart, each window comes back behind a grayed picture of how it last looked, until its app is ready (your choice on T426). Which windows of other makers' apps should get such a picture? Why it is a question: other makers' apps have no way to tell the desktop that a window is private. We tried Firefox and Chromium. With a page open, Chromium's private window looks to the desktop exactly like an ordinary one. Firefox says it only in its title, late, and in the person's language. Neither browser brings a private window back, so its picture would stand there for a window that never returns. With the third choice, most windows look as they did. A browser is a gray frame with its icon until it is back, so a private page never leaves a picture on the disk. For screenshots, recordings and shared screens, the page behind this proposes the following, unless you say otherwise. Our own apps can mark a window as hidden, and a password field is always covered. You can hide any window yourself from its menu or the dock, and also show one that its app hides. In a capture, a hidden window is a flat shape with a sign that it is hidden on purpose. Leaving it out would show what lies behind it. If you take a screenshot of that one window yourself, you get it as it is. There is a public proposal that would let browsers say it themselves. It is not agreed yet; when it is, we take it up and their ordinary windows get their picture too. (1: All of them. Everything looks as it did, but a private window can leave a picture on the disk; 2: None. Nothing private is kept, but most of the desktop comes back as gray frames; 3: All but browsers and password managers, which come back as a gray frame)
- 2026-12-24T01:38Z The page is accepted by the coordinator and the question is with the owner: which windows of other makers' apps get a picture for a restart. Nothing is built before the answer.
- 2026-12-24T04:19Z reworded: After a restart, each window comes back behind a grayed picture of how it last looked, until its app is ready (your choice on T426). Which windows of other makers' apps should get such a picture? Why it is a question: other makers' apps have no way to tell the desktop that a window is private. We tried Firefox and Chromium. With a page open, Chromium's private window looks to the desktop exactly like an ordinary one. Firefox says it only in its title, late, and in the person's language. Neither browser brings a private window back, so its picture would stand there for a window that never returns. New since this was first asked: two outside reviewers read the design, and both advise the second choice. They name messengers that lock themselves, banking apps and terminals too, whose last content would be seen in gray before the person unlocks the app. They also point out that the second choice costs less than it sounds. Most other makers' apps do not tell us which window is which yet, so only one window of each could have a picture, and sometimes the wrong one. I still lean to the third, because it is nearest to what you asked for and to what a Mac does. The pictures are in the person's own locked folder, and are shown only after they have signed in. With the third choice, most windows look as they did. A browser is a gray frame with its icon until it is back, so a private page never leaves a picture on the disk. For screenshots, recordings and shared screens, the page behind this proposes the following, unless you say otherwise. Our own apps can mark a window as hidden, and a password field is always covered. You can hide any window yourself from its menu or the dock, and also show one that its app hides. In a capture, a hidden window is a flat shape with a sign that it is hidden on purpose. Leaving it out would show what lies behind it. If you take a screenshot of that one window yourself, you get it as it is. There is a public proposal that would let browsers say it themselves. It is not agreed yet; when it is, we take it up and their ordinary windows get their picture too. (1: All of them. Everything looks as it did, but a private window can leave a picture on the disk; 2: None. Nothing private is kept, but other makers' apps come back as gray frames with their icon; 3: All but browsers and password managers, which come back as a gray frame)
- 2026-12-24T05:05Z The page is on main in cedadf6c4.
- 2026-12-26T12:08Z answered: What does macOS do?
- 2026-12-26T12:09Z asked: You asked what macOS does. It keeps a picture of every window, of every app, unless the app says no for that window. That is the first choice below, with one difference: on a Mac an app can say no. Firefox does say no there, for its private windows only. Its ordinary windows may be pictured. For Chromium's private windows I found no such word in the files I read, so I cannot say. The Mac keeps the pictures encrypted, and shows them only until the app is ready. I read this in Apple's and Firefox's own code and in one developer's study. I did not try it on a Mac. On Linux an app has no way to say no yet. So we cannot copy the Mac fully: we would picture Firefox's private windows, which a Mac never does. That is why I still lean to the third choice. It is the Mac's way for nearly all apps, and we say no for browsers and password managers, as they cannot say it themselves. Once the public proposal is agreed and browsers use it, their ordinary windows get a picture too, as on a Mac. What the third choice does not cover: messengers that lock themselves, banking apps and terminals. Their last content would be seen in gray for a moment after you sign in. For this reason two outside reviewers advise the second choice. So, which windows of other makers' apps should get a picture after a restart? (1: All of them, as on a Mac. A private window can leave a picture on the disk, as it cannot say no here; 2: None. Nothing private is kept, but other makers' apps come back as gray frames with their icon; 3: All but browsers and password managers, which come back as a gray frame)
- 2026-12-26T12:09Z The owner asked what macOS does. Read, not tried on a Mac:
  - Every window that takes part in the Mac's restoring is pictured, unless the app turns it off for that window (AppKit's header, `disableSnapshotRestoration`: "While snapshot restoration is disabled, the window will not be snapshotted for restorable state").
  - Firefox turns it off for private windows only (its source, `nsCocoaWindow.mm`: "Make sure that window titles don't leak to disk in private browsing mode due to macOS' resume feature").
  - Chromium: no such call in the three window files read. That does not show that there is none.
  - The pictures are encrypted, with a key in the person's keychain (one developer's study of the format).
  - The question is with the owner again, with this answer first. The lean stays 3.
- 2026-12-27T03:04Z answered: option 3 (All but browsers and password managers, which come back as a gray frame); Ok for all but browsers and password managers, and let's only store the pictures on actual shutdown, and clear them on start. How would these interact with btrfs snapshots? Can we exclude some things from snapshots? Let's work on a way for apps to say NO for a given window. Are there proposals at the wayland level? Can we introduce our own protocol with the goal of upstreaming it later?
- 2026-12-27T03:04Z The owner has answered: the third choice, with pictures stored only at a shutdown and cleared at the next start, and three questions (snapshots, a way for apps to say no, a protocol of our own to bring upstream later).
  - Next, text only: the answers to the questions, then T426's page and T065 in line with them.
- 2026-12-27T03:12Z The pages are in line with the owner's answer, for the coordinator to read: kit/t1139-answer. Text only.
  - Pictures are written only as the computer shuts down or restarts, and read and deleted at the next sign-in. There are none after a sign-out, a crash or a power cut.
  - Snapshots: they go to the cache folder, a btrfs subvolume of its own. A snapshot shows it empty, and the backup reads the snapshots.
  - Browsers and password managers are known by what their launcher files say, and by a short list of ours. Of the 3,429 apps in Flathub's list, 41 say or behave as a browser, 51 say security, and 17 more keep passwords or codes without saying it.
  - Tried on our compositor: Firefox 162 uses the public protocol for windows that come back, as it is installed. It names its private window too, and never brings it back. If it left that one out, our rule would give it no picture and no frame.
  - For recordings, the public proposal is neither agreed nor among the experimental protocols today. A word of our own, to bring upstream later, is possible; three ways with their cost are on the page.
  - Nobody outside was written to. What is left for the owner is with the coordinator.
- 2026-12-27T03:19Z asked: Your answer is in the design: pictures for all but browsers and password managers, taken only as the computer shuts down or restarts, and cleared at the next start. After a sign-out, a crash or a power cut there are none, and windows come back behind the gray frame. Your questions: Snapshots: yes, a folder can stay out, and the one we use already does. The pictures go to your cache folder, which is a btrfs subvolume of its own. A snapshot shows it empty, and the backup is made from snapshots. No app can read that folder. A way for apps to say no, for these pictures: an agreed public protocol is enough. An app names the windows it wants back, and a window it does not name gets no picture. We tried Firefox 162 on our compositor: it uses that protocol already, but names its private windows too, though it never brings them back. If Firefox left them out, that would be its no. A way for apps to say no, for screenshots, recordings and shared screens: there is a public Wayland proposal, open since October 2025. It is neither agreed nor listed as experimental today. I could not read where its discussion stands. Our own protocol, to bring upstream later: yes, we can. A new one goes in as experimental after two weeks of review. To be agreed it needs two member projects, one open app that uses it and one open desktop that answers. We would have the app and the desktop. My pick is a word of our own now, for our own apps only, in the same shape as the public proposal. When it works here, we join the public discussion with what we learned, and ask Firefox's makers to leave private windows out. Nobody has been written to so far. The cost is two ways to say the same thing until the public one is agreed. For other makers' browsers, a screenshot or recording still shows a private window until they use it, unless you hide the window yourself from its menu. How do we go on? (1: Our own word now, and ask both once it works here; 2: Our own word now, and write to nobody yet; 3: Wait until the public one is agreed; 4: Explain more)
- 2026-12-27T03:19Z The two pages are on main: hidden-from-captures.md and restoring-apps.md say what the owner chose on 2026-12-27. The way for apps to say no is with the owner.
- 2026-12-27T03:19Z checked: The owner has chosen, and T426's page and T065 say the same
- 2026-12-27T06:45Z For the build plan: a window that closes is seen for a quarter of a second more as a picture of the compositor's own (T1116). Where a window is hidden from captures, that picture has to be hidden too.
- 2026-12-30T00:54Z priority: high
- 2026-12-30T02:54Z answered: option 1 (Our own word now, and ask both once it works here); And so by default we take screenshots of everything else. I think it's fine as long as we are very strict about deleting these images as soon as they're not needed anymore, and never letting any other app see them.
- 2026-12-30T02:55Z The owner, 2026-12-30: "Our own word now, and ask both once it works here; And so by default we take screenshots of everything else. I think it's fine as long as we are very strict about deleting these images as soon as they're not needed anymore, and never letting any other app see them."
  - So: a word of our own for our own apps first. The makers of the public proposal and of Firefox are asked once it works here, and the owner sees that text before it is sent.
  - Two rules for the kept pictures, each with a check: deleted the moment they are not needed, and seen by no other app, one outside a sandbox included. The second is stricter than the page, which counts on sandboxes alone.
- 2026-12-30T04:37Z assigned: kit-coordinator
- 2026-12-30T04:37Z The work goes on in two parts: T2694 (an app marks a window or a password field, and captures leave it out) and T2695 (the pictures kept over a restart).
  - Both are built in part and handed to the next Kit session. This task follows them; no agent works on it by itself.
