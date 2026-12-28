---
id: T1902
title: Desktop: report feedback in a few seconds, with a screenshot if wanted
status: in-progress
owner: t1902-feedback
area: kit
created: 2026-12-27
updated: 2026-12-27T02:14Z
waiting: the owner
preview: canvas kit/t1902-feedback: Desktop: report feedback (to try); Desktop: report feedback, the two forms; Desktop: report feedback, the picture; Desktop: report feedback, what goes with it; Desktop: report feedback, after Send, and from a notice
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
