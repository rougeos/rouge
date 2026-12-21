---
id: T352
title: Display scale: the seams of the exact way, the filter, and a way for the owner to switch
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T14:31Z
---

## Goal

What the outside review of the display scale work (T292) left, and what the owner needs to compare the two ways fairly. None of it shows at whole scales, which are today's default.

- Seams in the exact way at 1.25, 1.5 and 1.75: a window's content and its frame round their far edges differently, so a line of one pixel opens or overlaps between a bar and its content, and between neighbors, depending on where the window sits.
- The filter used to enlarge a surface is chosen from the screen's scale alone, so a client drawing at 2 on a screen at 3 is enlarged with uneven pixels. It should be chosen for each surface.
- A bar piece can be read one pixel wider or narrower than its place at a half scale.
- In the shrink way, a window opened after the switch is told the screen's scale and not the one it is composed at, so it is softer than its neighbors.
- Comparing the two ways on the play image takes a line of code typed as root. A plain command, or buttons in the development strip, would let the owner switch scale and way.

## Done when

- [ ] Each of the four faults has a check, written first and seen to fail on both renderers, then its fix
- [ ] On the play image, the scale and the way are switched with one short command or from the strip, and the docs say how
- [ ] The owner has what is needed to compare the two ways on a real screen (T292's last item)

## Log

- 2026-12-21T14:07Z started
- 2026-12-21T14:07Z assigned: display scale agent
- 2026-12-21T14:20Z Started from main 42309b95 on kit/t352-scale-follow-up. Checks first (218d36a8, d43199b6), run on main's head on the remote machine, both renderers:
  - C2 (a) fails as it should: a buffer at 2 on a screen at 3 is enlarged with nearest (the pattern's wrap 254, 255, 0, 0, 1: no pixel between). The control passes: a buffer at 1 alone at 3, sharp 3x3 blocks.
  - The sibling passes before any change. state.rs commit() tells every surface its scale again (draw_scale), so a window made after a switch to the shrink way hears 1.5 then 2 before its first configure and never draws at 1.5. The one-line fix is kept (no wrong first event); the check stays as a guard.
  - The seam check's first form also failed at 1 and 2 (the test painter's title covers the line in the middle of the bar); it now reads the line's two ends. Running it again before the fix.
  - Item 4: proposed to the coordinator a command of the session tool, rouge-session scale USER [S|default] [exact|shrink], against buttons in the dev strip (a protocol or a socket path for a kit app, and a design round).
- 2026-12-21T14:20Z Item 4 ruled by the coordinator, on the scale agent's proposal: a command of the dev image's session tool, rouge-session scale USER [S | default] [exact | shrink], as a patch for the image's third push. Buttons in the development strip were set aside: they would need a way from an app to the compositor's scale that a client could reach, with its security review, and a design round.
  - Corrected by the agent's check: a window opened after a switch to the shrink way is told the wrong scale and then the right one before it first draws, so it is not softer than its neighbors; the wrong first event is removed all the same.
- 2026-12-21T14:31Z Item 4, the coordinator chose a command of the session tool. Written as a patch for the image agent (third push of base/kit-play); nothing pushed under os/:
  - rouge-session scale USER [S|default] [exact|shrink], about 70 lines;
  - a bullet in os/docs/dev-image.md;
  - a line in the image's G3 check: scale 1.5, shrink, exact, each answered; 1.5x refused with exit 2.
  - The OS coordinator read it, asked for three changes (no echo of the display's value; the answer bounded and taken only as a JSON object; printable characters only), and they are in.
  - Tested on the remote machine: the real script with stand-ins for id, systemctl and setpriv, against a fake control socket, 17 cases (the requests sent, the refusals, the bounds, non-JSON, a list, escape characters, a 100,000-character answer). Not tested on the image itself.
  - Items 1 to 3: the fixes (d082c662, 52eb6e3d) pass every new check on both renderers (seen failing before: the seams at 1.25, 1.5 and 1.75 both ways, the window's picture changing with its place, the filter at 3); 23 unit tests, clippy clean. Running the whole check now.
- 2026-12-21T14:31Z Correction to the goal, on the shrink way's new window: it is not softer than its neighbours.
  - A window opened after a switch to the shrink way was told the screen's scale (1.5) when its fractional object was made, then the right one (2) at its first commit, before its configure; so it never draws at 1.5.
  - The fix (new_fractional_scale tells draw_scale()) removes the wrong first event. Its check passed before the fix and stays as a guard.
  - The goal's line is not changed here: the task tool changes no words of a goal; the coordinator can.
