---
id: T650
title: Files — Quick Look for the current selection
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T06:43Z
waiting: the owner
parent: T102
preview: canvas kit/t650-files-quick-look: Quick Look
---

## Goal

The owner, 2026-12-23 UTC

“Quick look is more important than preview by the way. Even though they will probably share some code.”

Make Files the first place to try Quick Look. Show the selected file in place without launching Preview or changing the default app. Kit owns the shared panel in T102. Work with Kit on a sample interaction before wiring real files.

Try Space to show and dismiss, Escape to dismiss, and arrow keys to move through the list. Review the interaction with the owner. Keep the initial sample independent of thumbnail storage, the Preview editing decision and the choice of decoder.

## Thread

- 2026-12-23T06:42Z agent, iteration 1: Quick Look opens inside Files. Sketches contains three sample images and starts with High noon selected.
  - Click an image name and press Space, or use the eye beside Search. Try Up and Down to change the picture while the panel is open.
  - Press Space or Escape to close it. The selection stays in Files. The sample uses generated artwork and reads no personal files.
  - your turn: How does the panel feel while moving between images? What would you change?

## Done when

- [ ] Review a working sample in Files with the owner. Try showing the selection, stepping between files and dismissing the panel without losing the selection or the keyboard.
- [ ] Use Kit’s shared Quick Look interface for a real local file. A late result cannot replace the current file or reopen a dismissed panel. Keep typing in a field and normal file opening independent.
- [ ] Verify on the installed system on both architectures. Measure time to visible content on the first request and subsequent selections. Record what still needs other file types or integrations.

## Log

- 2026-12-23T06:35Z started
- 2026-12-23T06:36Z T651 asks where to ship the panel and dialogs. It does not block this sample. OS T640 is measuring the cost of starting the decoder separately from drawing the image.
  - The sample uses images first. Keep interactive requests independent of the thumbnail queue so scrolling cannot hold up Quick Look.
- 2026-12-23T06:36Z The Files table claims typed characters, including Space, before commands. Its key handler can invoke Quick Look while normal Up and Down move the selection. The search field keeps its own typing and Escape.
  - The initial design uses the three image views from T643. The temporary panel stays beside the selected names and uses trusted bytes only.
- 2026-12-23T06:36Z Kit moved T102 to the front of its plan. The two agents will coordinate on a single focused Files entry and use this thread for feedback. The first sample needs no deployed service.
- 2026-12-23T06:39Z Kit clarified the division of work. Files will build the sample panel. Kit will propose the calling interface and cover missing framework controls. The decision on shipping stays open in T651.
- 2026-12-23T06:41Z The Quick Look canvas starts in Sketches with one of three generated coastal scenes selected. Files supplies the temporary panel for this round per Kit #3879.
  - The existing Table handles Up and Down. A plain Space in the table invokes the same command as the eye button. The panel is a nonmodal sibling of the table.
  - The first focused type check on the fixture passed. The offscreen renderer is waiting behind the shared macOS build lock.
- 2026-12-23T06:42Z The Files type check passed. Offscreen light and dark renders show the noon and evening views, each with the filename, dimensions and close button. All three filenames remain visible.
  - The pictures use preset selections and an open panel. Input and focus are still for the interactive round. Sent the renders for Apps review before registration.
- 2026-12-23T06:42Z preview: canvas kit/t650-files-quick-look: Quick Look
- 2026-12-23T06:42Z I reviewed the light and dark sample panels with two different pictures. Each matched the selected row. The screenshots preset the open state. Keyboard behavior is still under review.
  - Kit proposed a panel driven by the caller’s selection. Retire outstanding requests on dismissal and replacement, including when a later selection returns to the first file.
- 2026-12-23T06:42Z Correction after Kit’s review. The backend excludes whitespace from Table type selection. Space and Escape were already bound in the window keymap, and I removed the redundant table handler.
  - Open Preview is registered. The first iteration is waiting for the owner. Later verification should cover holding Space, smaller windows and focus after a pointer click on Close.
- 2026-12-23T06:43Z The shared macOS native build lock has held up the regular snapshot command for four minutes. Drawing with the existing matching native module took about three seconds. The Files preview can stay in place while Kit prepares the shared panel.
