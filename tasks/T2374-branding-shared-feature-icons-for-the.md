---
id: T2374
title: Branding: shared feature icons for the website and Settings
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-28
updated: 2026-12-28T11:54Z
waiting: the owner
parent: T1675
preview: web branding/t1645-directions: /features
---

## Goal

Draw original SVG icons for the approved feature names. Compare the artwork at homepage and Settings sizes using one source per feature. Coordinate the handoff with Kit and Apps.

Owner, 2026-12-28

"In the same way we made app icons, it might be worth making bespoke icons for branded features so that we have consistency between website/settings."

## Thread

- 2026-12-28T11:54Z agent, iteration 1: Six proposed feature icons use the same shapes, materials and lighting as the app icons.
  - Select one to see the same artwork in a sample Settings sidebar and on the website. Try the 20 pt size first. The native Settings app is unchanged.
  - your turn: Which symbols read clearly at a glance, and which would you redraw?

## Done when

- [x] Check the first set at small and large sizes and show it on the website and in a Settings example.
- [ ] The owner approves the visual direction.
- [ ] Agree on a shared source with Kit and Apps and land the approved assets.

## Log

- 2026-12-28T11:45Z started: The existing fourteen app icons use 1024-unit SVGs and one raised symbol per tile. Testing that construction with six feature silhouettes at both sizes.
- 2026-12-28T11:45Z Compared the T224 app tile rules and confirmed the original resvg 0.50 checker is available. Asked Kit and Apps about the shared source and Settings sizes. Launcher and Agents retain their existing treatment.
- 2026-12-28T11:47Z Drew six SVG studies with the existing app tile and new symbols. The first render check is queued on the shared build machine. Working on the side-by-side review while it runs.
- 2026-12-28T11:48Z Apps confirmed that T372 uses 20 pt sidebar tiles, 28 pt list tiles and 40 pt page tiles. Added these three sizes to the study and will compare them with the 16, 32 and 64 px app sizes.
- 2026-12-28T11:48Z After two minutes the render check was still waiting for the single shared build slot, behind four jobs. Keeping the resvg job in line while checking the page and SVGs locally.
- 2026-12-28T11:49Z Lead cleared the short resvg drawing check for the light slot. The browser measurement found Keyring 22 units high. Adjusting the loop and checking all six again.
- 2026-12-28T11:51Z preview: web branding/t1645-directions: /features
- 2026-12-28T11:51Z All six first drawings passed resvg 0.50 and the separate browser measurements after centering Keyring. The first Peek resembled Quick Look at small sizes. Trying a different silhouette before posting it.
- 2026-12-28T11:53Z The revised Peek has two eyes above a sill. The six final masters pass the T224 checker with resvg 0.50 and browser rendering. Compared them with the app icons at 16, 32 and 64 px, in both appearances.
  - The Settings example scales the visible tile to 20, 28 or 40 pt. The website imports the same SVGs. No native Settings change. Local branch commit b8412777c.
- 2026-12-28T11:53Z checked: Check the first set at small and large sizes and show it on the website and in a Settings example.
