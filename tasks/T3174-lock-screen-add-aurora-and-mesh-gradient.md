---
id: T3174
title: Lock screen: add Aurora and Mesh Gradient shader backgrounds (from anomalyco/bleed, MIT)
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T04:40Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T310
preview: canvas kit/t3174-lock-gallery: Lock screen backgrounds
---

## Goal

Add Aurora and Mesh Gradient GPU shader scenes as additional lock screen background options alongside the current Gold scene.

The owner, 2027-01-01: "The bleed.build homapage (open source) has some cool shaders. I'd like to re-use some for other possible lock screens. The aurora and mesh gradient ones are particularly cool."

Upstream source & licensing:
- Repository: https://github.com/anomalyco/bleed (MIT licensed — compatible with both kit/ MIT OR Apache-2.0 and desktop/ GPL-3.0-only; record MIT copyright/attribution cleanly in NOTICE per D477).
- Exact WGSL shaders in pkg/shaders/presets.blood:
  - preset_aurora (lines 151-197): 12-line lightweight WGSL northern-light curtains (bg, color1, color2, speed, scale, intensity, tilt).
  - preset_mesh_gradient (lines 99-150): 18-line lightweight WGSL four-color organic swirling mesh gradient with fine grain (color1..4, speed, distortion, swirl, grain).
  - (Other presets in the same file such as grain_gradient, chromatic_glass, and liquid_metal may also be worth keeping in mind for later.)

Requirements:
- Implement both as named SceneView GPU scenes matching lock-look's contract (shared clock, reduced-motion isHeld freeze, corner radius, clean clock contrast/legibility, and unlock transition support).
- Run a design round with the owner in Canvas (Open Preview) to tune palettes (including person-color/accent variants if appropriate), motion speed, grain/intensity, and clock legibility before wiring into lock screen / Settings wallpaper-and-lock-screen selection.
- Measure idle/active power draw on M1 Air (both are very cheap math shaders, no raymarching).

## Choice

Which of these backgrounds should the lock screen offer, besides today's Gold?

You asked for some to compare, with a lock screen in front. Press Open Preview: it shows our real lock screen, and the "background" switch changes what is behind it. Gold is the first. The eight new ones:

- Aurora and Mesh Gradient, the two you named
- Cloudsea, Dunes, Windowlight and Fluted: scenes that move very slowly
- Grain Gradient and Smoke Ring

Name as many as you like. Those you pick are polished and can later be chosen in Settings; the others are deleted. Gold stays what a new computer shows, unless you say otherwise.

I would keep Aurora, Cloudsea and Windowlight. They look the most different from each other and from Gold, and the clock is easy to read on all three. I would drop Smoke Ring and Grain Gradient: their bright lower half turns gray behind the password field.

Not measured yet: how much battery each one uses while the computer is locked. I measure the ones you pick on the M1 Air before they ship, and one that costs too much is slowed down or dropped.

## Done when

- [x] MIT attribution recorded cleanly in NOTICE for reused shader code from anomalyco/bleed
- [ ] Aurora and Mesh Gradient SceneView shaders implemented with shared clock, reduced-motion freeze, and clock legibility
- [ ] Design round completed with the owner via Open Preview
- [ ] Verified on both architectures (and power-checked on M1 Air)

## Log

- 2027-01-02T01:12Z Queued by Kit, right after the coordinator's change of session tomorrow. It uses the same place as the light on the lock screen (T3116), so what the owner says there counts here too.
  - First step: both backgrounds in Open Preview, each in light and dark, with the clock and the password field over them, and two or three sets of colors and speeds
  - To be shown with it: what each costs in power while the computer is locked, and that they stand still with Reduce Motion and on a dark screen
- 2027-01-02T01:14Z Owner 2027-01-01: "Have an agent put some in a preview with a fake lock screen in front so that I can compare and pick (in a task in inbox)."
  - Expanded scope for the Canvas preview gallery (comparing live against our current Gold scene, with the lock screen clock/prompt in front so legibility and feel can be judged directly):
  - anomalyco/bleed (MIT, WGSL in pkg/shaders/presets.blood): Aurora, Mesh Gradient (and optionally Chromatic Glass / Grain Gradient)
  - dawidolko/Slowlight (MIT, WGSL in wallpapers/): curated 3-4 ambient standouts (e.g. cloudsea, dunes, fluted, windowlight)
  - paper-design/shaders (Apache-2.0, GLSL -> WGSL in packages/shaders/src/shaders/): curated 2-3 standouts (e.g. GrainGradient, SmokeRing, FlutedGlass or MeshGradient)
  - Deliver as an Open Preview Canvas entry on a kit/ branch wired into T3174 (tools/task preview + tools/task ask) so the owner can open it straight from their Tasks inbox, switch between candidates live with the lock screen overlay in front, and pick which ones to keep and polish.
- 2027-01-02T01:16Z The owner, 2027-01-01: "Have an agent put some in a preview with a fake lock screen in front so that I can compare and pick (in a task in inbox)."
  - So it becomes one gallery in Open Preview: our real lock screen in front, a switch between 8 to 10 backgrounds, and today's Gold among them to compare with. Candidates with a clean license: anomalyco/bleed (MIT), dawidolko/Slowlight (MIT), paper-design/shaders (Apache-2.0). Then the question in the owner's inbox
- 2027-01-02T04:40Z t3174-lock-gallery: gallery on kit/t3174-lock-gallery (0068bfa599), entry 'Lock screen backgrounds': today's gold and eight backgrounds behind the real lock screen, switched by one control
  - Stills in light and dark and movement looked at off screen on a Mac; nothing opened, not yet seen in Open Preview
  - Ported from bleed (MIT), Slowlight (MIT) and Paper Shaders (Apache-2.0); notices recorded
  - Not done: power, Linux and x86_64, a whole run
- 2027-01-02T04:40Z checked: MIT attribution recorded cleanly in NOTICE for reused shader code from anomalyco/bleed
- 2027-01-02T04:40Z preview: canvas kit/t3174-lock-gallery: Lock screen backgrounds
- 2027-01-02T04:40Z Coordinator: looked at all nine backgrounds, in light and dark, and at first and last pictures of their movement. Good enough to choose from. The three license texts on the branch are the same as in their sources.
  - Seen off screen only: nobody has opened the preview's window yet
  - Before any of them ships: what it costs in power on the laptop, and its license text in the image
- 2027-01-02T04:40Z asked: Which of these backgrounds should the lock screen offer, besides today's Gold? You asked for some to compare, with a lock screen in front. Press Open Preview: it shows our real lock screen, and the "background" switch changes what is behind it. Gold is the first. The eight new ones: - Aurora and Mesh Gradient, the two you named - Cloudsea, Dunes, Windowlight and Fluted: scenes that move very slowly - Grain Gradient and Smoke Ring Name as many as you like. Those you pick are polished and can later be chosen in Settings; the others are deleted. Gold stays what a new computer shows, unless you say otherwise. I would keep Aurora, Cloudsea and Windowlight. They look the most different from each other and from Gold, and the clock is easy to read on all three. I would drop Smoke Ring and Grain Gradient: their bright lower half turns gray behind the password field. Not measured yet: how much battery each one uses while the computer is locked. I measure the ones you pick on the M1 Air before they ship, and one that costs too much is slowed down or dropped.
