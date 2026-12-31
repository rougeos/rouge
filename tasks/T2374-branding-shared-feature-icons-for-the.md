---
id: T2374
title: Branding: shared feature icons for the website and Settings
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-28
updated: 2026-12-31T06:57Z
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
- 2026-12-31T01:27Z owner: Rewind: good.
  - Peek: I like the idea, maybe tweak the spacing a bit so that bar is a little wider vs head. Keep current version too. Give me options.
  - Keystone: Yes. Though shape look maybe 1-2px too low?
  - Workbench: Looks a little like an A. Give me a few more options.
  - Keyring: yes, but let's see next to the passwords app icon to make sure it's not too close.
  - Tether: let's try aligning the shape instead of having an offste.
- 2026-12-31T01:27Z agent, state: I’ll keep Rewind and the original Peek, add wider Peek bars and new Workbench options, raise Keystone, align Tether and show Keyring beside Passwords.
- 2026-12-31T01:37Z agent, iteration 2: Which versions of Peek, Keystone, Workbench and Tether look best to you? Can you tell Keyring and Passwords apart at 20 pt?
  - Open Preview and choose a feature at the top. A is always the original. Clicking a drawing updates the Settings and website examples.
  - Peek — B and C show more of the bar on either side of the head. C shows the most.
  - Keystone — B raises the arch slightly, about one pixel in the large preview.
  - Workbench — B has square legs, C has drawers and D is a toolbox.
  - Tether — B centers both halves on the same diagonal. C turns the link horizontal.
  - Keyring — Compare the pink diagonal key with the Passwords app’s green horizontal key. I kept Rewind as you liked it.
  - your turn: Reply here with a letter for each of the four features and a note on the keys.
- 2026-12-31T06:57Z agent: Which icons should we use on the website and in Settings?
  - In Open Preview, pick a feature and click a drawing to try it in both places. A is the original. Reply with one letter for each feature or tell me what to change.
  - Peek A–C varies the width of the bar. Keystone A–B moves the arch up slightly. Workbench A–D includes a toolbox. Tether A–C changes the alignment of the links.
  - Then select Keyring at 20 pt. The preview shows its pink key beside the Passwords app’s green key. Can you tell them apart at a glance? If yes, I’ll keep Keyring. If no, I’ll redraw it.
  - Rewind stays as you approved it. I’ll share the approved drawings with the desktop and apps teams.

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
- 2026-12-28T12:47Z Kit confirmed the shared SVG location in #15686. Apps had agreed in #15606. Use stable filenames under kit/design/feature-icons/ and localize visible labels separately. Keep SkyDive out of the names. The study stays on the design branch pending owner approval, with no native changes.
- 2026-12-31T01:27Z Owner, 2026-12-30, on the first icon set
  - “Rewind: good.
  - Peek: I like the idea, maybe tweak the spacing a bit so that bar is a little wider vs head. Keep current version too. Give me options.
  - Keystone: Yes. Though shape look maybe 1-2px too low?
  - Workbench: Looks a little like an A. Give me a few more options.
  - Keyring: yes, but let's see next to the passwords app icon to make sure it's not too close.
  - Tether: let's try aligning the shape instead of having an offste.”
- 2026-12-31T01:31Z Drew two Peek widths, a raised arch, three Workbench alternatives and two ways to align Tether. Compared the existing Keyring with the Passwords SVG from Kit. The first Keystone lift missed the centering tolerance by less than one master unit. Trying a smaller lift and checking the link spacing.
- 2026-12-31T01:34Z All eight variations, six originals and the Passwords app icon passed the Kit resvg 0.50 checks. The arch now sits eight units higher, about 1.4 pixels at the comparison size. The diagonal link’s box and mass both center on the tile. The web type check passed. Reviewing the interactive page at phone and desktop widths.
- 2026-12-31T01:37Z Local design commit 8c3741f467 on branding/t1645-directions. The six originals are intact. Only /features imports the eight new SVGs. Keyring uses the existing Passwords drawing for comparison.
  - Checked all 14 feature drawings at 20, 28 and 40 pt at four widths (320, 390, 780 and 1120 px), across light and dark appearances. All 168 combinations matched in the Settings and website examples, with no overflow or image errors. The type check passed. No homepage or native Settings changes.
