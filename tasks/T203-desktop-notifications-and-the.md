---
id: T203
title: Desktop: notifications and the notification center, candidates to choose from
status: in-progress
owner: overlays agent
area: kit
created: 2026-12-18
updated: 2026-12-18T23:27Z
---

## Goal

The owner, 2026-12-18: "In the same way that you started explorations for system overlays, let's also start explorations for: - Notifications + notification center (let's consider multiple options, the one on the right like macOS, but also the one on the middle like Gnome). Feel free to look at more OSes for inspirations. - Spotlight-like launcher. - App launcher (app-grid type launcher)." This task is the first item: a notification as it arrives (the banner: where on the screen, its size and material, what it holds, its actions, how several stack, how long it stays, what a press does) and the place where past notifications are read (the notification center: a panel at the end of the screen as macOS, a panel under the middle of the menu bar with the calendar as GNOME, and what other systems do), drawn by the shell. Candidates with made-up notifications in the canvas, for the owner to choose; nothing is built into a shell before that.

## Done when

- [x] A written comparison of how the main systems do it (macOS, GNOME, Windows 11, KDE Plasma, iOS and iPadOS, Android, and any other worth reading), in kit/design, with what each gets right and wrong and what the candidates take from them
- [x] Candidates in the canvas under Prototypes / Desktop, over the desktop prototype, with made-up notifications: the banner (single, several, with actions, long text, with a picture, critical) and the center (at the end of the screen, and under the middle of the bar; empty, a few, many, grouped by app), light and dark, and one inbox question for the owner
- [ ] The chosen design built as a shell piece in the desktop prototype; what it needs from the base system and from apps listed for the OS coordinator

## Log

- 2026-12-18T22:15Z assigned: overlays agent
- 2026-12-18T22:15Z started
- 2026-12-18T22:19Z The owner, 2026-12-18, on the hover rule: "No-hover is not a 100% rule. More of a general design principle. Notifications are not \"normal\" UI anyway." (D62, refined.) Hover may be used where the surface is not an ordinary control and it is the better design; each use is named with its reason in the report.
- 2026-12-18T22:19Z Started: branch kit/t203 from origin/main. Read the converted overlay, desktop.tsx, status-items.md (T193). Research: GNOME's banner code read (4 s, one banner at a time, a queue of 3, critical never times out); Windows 5 s default (5 s to 5 min in accessibility settings); KDE 5 s (1 to 120 s); Android heads-up 5 s; macOS banners about 5 s, alerts stay. Owner's refinement on hover noted: hover allowed for notifications where it is the better design, each use named, everything reachable without a pointer.
- 2026-12-18T22:32Z Built at ea6194f9: kit/design/notifications.md (research on macOS, GNOME, Windows 11, KDE, iOS, Android and others; candidates; recommendation; two proposed questions), desktop/notificationCard.tsx, notificationCenter.tsx, notifications.ts, notifications.canvas.tsx (5 entries), an optional pressable clock on Desktop (additive), and notification_checks in the prototypes' behaviour check. Remote checks: tsc clean, structure test passes, the 5 entries snapshot in light and dark with no error (pictures looked at), notification_checks 12 PASS and overlay_checks 8 PASS. Starting the workflow run.
- 2026-12-18T23:10Z Run 50402419012 (ea6194f9) failed only in unit-pictures: the picture checks read texts and controls that shared a parent as one row (captions beside panels, the calendar's days beside its month buttons), and read the light sliders of center C against the entry's ground. Fixed by grouping each label with its controls, the cases on the desktop's wallpaper, center C on the canvas's ground; the picture checks pass on the remote at 2775a732. Starting a new run.
- 2026-12-18T23:27Z checked: A written comparison of how the main systems do it (macOS, GNOME, Windows 11, KDE Plasma, iOS and iPadOS, Android, and any other worth reading), in kit/design, with what each gets right and wrong and what the candidates take from them
- 2026-12-18T23:27Z checked: Candidates in the canvas under Prototypes / Desktop, over the desktop prototype, with made-up notifications: the banner (single, several, with actions, long text, with a picture, critical) and the center (at the end of the screen, and under the middle of the bar; empty, a few, many, grouped by app), light and dark, and one inbox question for the owner
- 2026-12-18T23:27Z Run 50407991953 on 2775a732 passed (arm64: unit-pictures, conformance, both behaviour shards; notification_checks among the prototypes' checks). Run pictures of the five entries looked at, light and dark. A later docs-only commit 9b138c98 says where center C is drawn. Items 1 and 2 done; recommendation and two proposed questions in kit/design/notifications.md section 8, sent to the coordinator. Item 3 waits for the owner's choice.
