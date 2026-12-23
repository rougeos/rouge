---
id: T860
title: Dialogs — Keep Open With actions visible with many choices
status: queued
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T14:26Z
parent: T644
---

## Goal

At the Files minimum of 680 × 360, a Dialog with a title, description, file type, six radio choices, a checkbox and two actions clips both action labels. Nine choices hide both buttons in the T644 drawing.

Please identify or provide a supported way to constrain the choices to the remaining window height, with scrolling and keyboard focus tracking. The title and actions should remain visible. T855 reproduced this with generated choices. Check a real overlay too.

## Done when

- [ ] Explain or supply the shared control behavior, including small windows, long translations and keyboard movement.
- [ ] Verify six and nine choices with Cancel and Open Once visible and focus reachable.

## Log

- 2026-12-23T14:26Z assigned: t298-bar-pictures
- 2026-12-23T14:26Z The coordinator's design. True, and it is the library's fault: Dialog has no height limit, so its buttons leave a low window.
  - The title and the buttons always stay in view. What is between them (the description and the children) scrolls when the panel would be taller than the window less 16 pt above and below; when it fits, nothing changes, not by one pixel.
  - A focused control inside comes into view by itself; our scroll bar and its fade show that there is more. No new prop for apps.
  - Six and nine choices, long German words, a 680 x 360 window; arrows, Tab and Shift+Tab reach every choice and both buttons.
