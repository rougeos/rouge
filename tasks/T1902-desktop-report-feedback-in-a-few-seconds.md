---
id: T1902
title: Desktop: report feedback in a few seconds, with a screenshot if wanted
status: in-progress
owner: t1902-feedback
area: kit
created: 2026-12-27
updated: 2026-12-31T06:51Z
waiting: the owner
preview: canvas kit/t1902-feedback-window: Desktop: report feedback (to try); Desktop: report feedback, just opened; Desktop: report feedback, with text; Desktop: report feedback, parts covered; Desktop: report feedback, cropped; Desktop: report feedback, without a picture; Desktop: report feedback, sending; Desktop: report feedback, sent; Desktop: report feedback, no network; Desktop: report feedback, from a notice's Report
---

## Goal

A person who notices something says so in a few seconds, from wherever they are, and can show it with a picture of the screen.

The owner, 2026-12-27: "Needed as part of the DE: and easy way to report feedback potentially with attached screenshot."

- It is something the person writes and sends. Reports that the computer makes by itself are another matter (D138), and need their own rules.
- A screen can show private things. So the person sees the picture and everything else that goes with the report before it is sent.
- The screenshot tool (D161, T065) and this take a picture in the same way. The way is built once, in the compositor.

It begins with a design round: how it is opened, what it looks like and where a report goes are the owner's to choose.

## Thread

- 2026-12-27T02:14Z agent, iteration 1: First look at reporting feedback. Open it with Control-Command-/, with "Feedback" in the launcher (the grid button in the dock), or from the menu at the top left. If the key does nothing, click the desktop once.
  - The picture in the preview is a drawn one: nothing is taken and nothing is sent. The menu at the top left is the Mac's own here, and ours on Rouge.
  - To try: type, drag over the picture to cover a part, Crop, leave the picture out. The other entries set the panel beside an ordinary dialog and show each state.
  - Three questions, each with my pick:
  - 1. Where does a report go? A file in a folder now, a small service of our own before the first release.
  - 2. Is the picture included unless you remove it? Yes: you see it before anything is sent.
  - 3. The key? Control-Command-/ on a Mac keyboard; on a PC keyboard Control, the Windows key and /.
  - your turn: what to change in the look, and the three answers
- 2026-12-31T00:21Z owner: - Let's go with the dialog variant (but not modal, as its own window).
  - make the screenshot full width.
  - Don't allow checking/unchecking the details, just show what will be sent.
- 2026-12-31T00:22Z agent, state: Read, all three: its own window, the screenshot at full width, and the details only shown. Drawing it now.
- 2026-12-31T00:49Z agent, iteration 2: Feedback is a window of its own now, with the screenshot at full width and the details only shown.
  - You can move it, and work in the windows behind it. Closing it keeps what you typed, until you send it.
  - The screenshot is as wide as the window's content. Under it: the whole screen or one window, Crop, and leave it out. Drag over the picture to cover a part.
  - "Also sent with your report" lists the three details. Nothing in it can be switched off.
  - To fit a small laptop screen, the text field starts at three lines. Without a picture it takes the picture's room.
  - The picture is a drawn one, and nothing is sent. This was tried with real input on Linux, not on a Mac.
  - your turn: Is the window right?
  - Where does a report go? (my pick: a folder for now, a small service of our own before the first release)
  - Is the picture in unless you remove it? (my pick: yes, you see it before anything is sent)
  - Is Control-Command-/ the right key?
- 2026-12-31T06:51Z agent: The questions again, with what they are about. This is the window in which a person tells us that something is wrong or missing. It opens with a key, from the launcher or from the menu at the top left. They write a few lines, and a screenshot is attached. Open Preview shows it; nothing is sent from there.
  - 1. Is the window right as it looks now?
  - 2. Where does a sent report go? My pick: for now it is saved in a folder on that computer. Before the first release we build a small service that receives the reports, so that they reach us
  - 3. Is the screenshot attached unless the person removes it? My pick: yes, they see it before they send
  - 4. Is Control-Command-/ the right key to open the window?
  - Always sent along, and shown in the window: the version of the system, the kind of computer with its memory, and the app that was in front or that quit

## Done when

- [ ] The owner has seen and tried it in a preview: how it is opened, what is written, the screenshot, what goes with it, sent, offline
- [ ] The owner has said where a report goes and what is sent with it
- [ ] The picture shows the screen as it was before the report was opened; the person sees it, can cut it, cover parts of it or leave it out, and nothing is sent that they have not seen
- [ ] It works from the launcher, by a key and from the notice about an app that quit, over a full screen app too, and with the keyboard and a screen reader alone
- [ ] Without a network the report is kept and sent later, and the person sees that
- [ ] No other app can take the picture, read a report or send one in the person's name; both outside readers have read that part

## Log

- 2026-12-27T01:46Z assigned: t1902-feedback
- 2026-12-27T01:50Z started
- 2026-12-27T02:08Z First iteration on kit/t1902-feedback: the preview 'Desktop: report feedback (to try)' with its stills, and kit/docs/proposals/report-feedback.md.
  - Checked: types; component structure and motion tests (15 pass); every entry drawn off screen in light and dark; launcher, notice knob, picture and details driven by presses, and the field has the keyboard as the panel opens.
  - Not checked: dragging a cover or a cut, the Control-Command-/ key, the notice's Report button (it shows under the pointer only).
  - Waiting for kit-coordinator to look before the owner is told.
- 2026-12-27T02:14Z preview: canvas kit/t1902-feedback: Desktop: report feedback (to try); Desktop: report feedback, the two forms; Desktop: report feedback, the picture; Desktop: report feedback, what goes with it; Desktop: report feedback, after Send, and from a notice
- 2026-12-27T02:14Z Took kit-coordinator's changes (Crop; "Feedback" in the launcher, found by report, bug and problem; the text takes the width without a picture) and posted iteration 1 to the owner.
  - The launcher's search learned an app's other words (rankApps), with a test seen to fail without them: a small change to the desktop's launcher that no installed app uses yet.
- 2026-12-31T00:22Z The owner, in the thread, 2026-12-31T00:21Z:
  - "Let's go with the dialog variant (but not modal, as its own window)."
  - "make the screenshot full width."
  - "Don't allow checking/unchecking the details, just show what will be sent."
  - So the panel is dropped. Not answered yet: where a report goes, whether the picture is in unless it is removed, and the key.
- 2026-12-31T00:23Z Making kit/t1902-feedback-window from joint-83: the dialog variant as its own window.
- 2026-12-31T00:27Z Committed the window variant on kit/t1902-feedback-window and pushed it; getting its macOS module.
- 2026-12-31T00:38Z Window variant drawn off screen in light and dark (10 entries); trying it with real input on a hosted Linux runner.
- 2026-12-31T00:48Z preview: canvas kit/t1902-feedback-window: Desktop: report feedback (to try); Desktop: report feedback, just opened; Desktop: report feedback, with text; Desktop: report feedback, parts covered; Desktop: report feedback, cropped; Desktop: report feedback, without a picture; Desktop: report feedback, sending; Desktop: report feedback, sent; Desktop: report feedback, no network; Desktop: report feedback, from a notice's Report
- 2026-12-31T00:48Z Preview now on kit/t1902-feedback-window at df05b83f23: the report as its own window, 10 entries, the macOS module built.
  - Tried with real input on a hosted Linux runner: typing, cover, crop, leave out, move, click behind, Escape, close, Tab, Send, offline and the notice.
  - Left for the coordinator: look, then tell the owner. Where a report goes, the picture by default and the key are still open.
