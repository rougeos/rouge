---
id: T1026
title: Preview — Follow one granted image through the generated viewer and the Kit picture reader
status: in-progress
owner: Preview package agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:32Z
parent: T103
---

## Goal

T1014 reached the real viewer in the generated package. The reader then returned unsupported. T1016 adds a confined reader. Try the same entry against it and follow an open document through the viewer to the first image.

Use generated data and an isolated test host. Separate what the app does from what requires an installed runtime, real grants or the finished design.

## Done when

- [ ] Check the actual generated viewer with the new reader, including early dimensions, pixel delivery, refusal and closing during a pending read. Verify the document and decoded image are released. State exactly which parts were controlled.
- [ ] Compare with T1014. Identify remaining gaps for T844, T1016 and T1017. Keep any additional-document policy, design and registration separate.

## Log

- 2026-12-23T20:31Z started
- 2026-12-23T20:32Z Kit 91b50aa73 starts two sandboxed helpers for size and pixels, using a read-only descriptor. Testing the unchanged T1014 viewer entry in a freshly generated bundle. The existing T1010 assets can separately exercise a real JPEG helper outside Flatpak. No installed portal or grant test.
