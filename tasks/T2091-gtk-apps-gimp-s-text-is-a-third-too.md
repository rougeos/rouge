---
id: T2091
title: GTK apps: GIMP's text is a third too large
status: done
owner: t378-toolkit-look
area: kit
created: 2026-12-27
updated: 2026-12-27T16:40Z
parent: T1844
---

## Goal

GIMP 3.2.8 from Flathub draws its text a third too large on our desktop. The desktop does not recognize it as an app built on GTK 3, so it gets the larger text at full size, as Tenacity did before its repair.

Found while the drop-down lists of GTK 3 apps were being looked at (T1844). The cause has not been looked at yet.

## Done when

- [x] GIMP from Flathub starts with the right text size on our desktop, seen in a picture beside another GTK 3 app
- [x] The cause is named, and it is checked whether other apps are missed the same way

## Log

- 2026-12-27T14:35Z started
- 2026-12-27T14:35Z The cause first; nothing is built yet.
  - One hosted job (gh-52123756480, arm64) records what GIMP has loaded at its first window, and what the desktop takes it for.
  - It does the same for eleven more apps on GTK 3 from Flathub: Darktable, RawTherapee, Rhythmbox, Shotwell, Xournal++, GnuCash, Geany, Meld, Remmina, Evolution and LibreOffice.
- 2026-12-27T14:47Z The cause is seen (hosted job gh-52123756480, arm64). GIMP's image library, GEGL, loads two plugins that need SDL. So SDL and libdecor are loaded at GIMP's first window, and the desktop leaves such apps out, since SDL draws windows of its own.
  - Of eleven more apps from Flathub none is missed: ten on GTK 3 (Darktable, RawTherapee, Rhythmbox, Xournal++, GnuCash, Geany, Meld, Remmina, Evolution, LibreOffice) and Shotwell, which is on GTK 4 by now.
  - Darktable loads SDL as well, but only after its first window, when the answer is already given.
  - Proposed to the coordinator: an app with GTK 3 and GEGL counts as GTK 3, as one with wxWidgets does since T1844. Nothing is built before the answer.
- 2026-12-27T14:47Z blocked: the coordinator's word on the proposed repair
- 2026-12-27T14:49Z started
- 2026-12-27T14:49Z The coordinator's word (14:48Z): build it, on a branch of its own from main. It is on kit/t2091-gimp at a688bf4b6: an app with GTK 3 and GEGL counts as GTK 3, whatever else it loads.
  - With it: a unit test with what GIMP had loaded, a case in app_scaled, and a line each in the compositor's README and the portal's page.
  - Running: a hosted job (gh-52125361708) that runs the step without the rule and with it, and takes GIMP's picture before and after beside Geany and Inkscape; and the desktop workflow (52125380807).
- 2026-12-27T15:13Z The first trial (gh-52125361708) proves nothing: its compositor was built without what the check needs, which since T1995 is a feature of its own. It runs again as gh-52128401854. The unit tests passed in it.
- 2026-12-27T15:26Z Checked: GIMP from Flathub has the right text size with the rule.
  - Workflow desktop 52125380807 on a688bf4b6: green in every arm64 job, 487 unit tests, the new case passes with both renderers. x86_64 was skipped. Two UNJUDGED lines, the file dialogs, are the same as before this change.
  - Hosted job gh-52128401854, without the rule: the new case fails (drawn at 1.0, want 0.75). With it: 379 pass, none fails.
  - A second line fails without the rule, from the same cause: an app that is not recognized gets a finger's scrolling unadjusted, about 4.5 times too far for GTK 3. The rule corrects that too; it was measured with the test's own window, not in GIMP.
  - GIMP 3.2.8 itself: unknown at 1.0 before, GTK 3 at 0.75 after. In the menu bar the word File is 26 pixels high before and 20 after, at scale 2; in Geany it is 20.
  - Not seen: a real screen, the image, x86_64.
- 2026-12-27T15:26Z checked: GIMP from Flathub starts with the right text size on our desktop, seen in a picture beside another GTK 3 app
- 2026-12-27T15:26Z checked: The cause is named, and it is checked whether other apps are missed the same way
- 2026-12-27T15:26Z blocked: the coordinator's landing
- 2026-12-27T16:40Z done

## Result

On main with the forty-second version (c8de522f3): GIMP is recognized as GTK 3 and gets the right text size.
