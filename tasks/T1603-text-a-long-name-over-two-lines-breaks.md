---
id: T1603
title: Text: a long name over two lines breaks at a word, and is cut only on its last line
status: done
owner: t160-cursors
area: kit
created: 2026-12-26
updated: 2026-12-29T03:19Z
parent: T780
---

## Goal

A file's name under a large icon has two lines. Where it is too long, its middle is left out, and today the first line can end inside a word.

The smallest example, in the dock's folder (T780): "Rental agreement, signed copy.pdf", 13 pt text in a tile 112 pt wide, 96 of it for the name. It is drawn as:

- "Rental agree…"
- "d copy.pdf"

It should break its first line at a word and be cut only on the last, for example "Rental" and then "agr…d copy.pdf".

A fresh reader who reviewed T780's second iteration named this first of what the owner is likely to object to. Files' large icons (T777) are to take the same cut.

Where it is made:

- The class is `line-clamp-2 truncate-middle` (T861). It keeps the last ten letters, and as much of the beginning as fits.
- The cut is chosen in the renderer, when it lays the text out. Our fork already carries a patch there, `kit/patches/rune/middle-tail-clamp-last-line.patch`.
- That patch fills the lines before the last only when a cut inside the whole text's last line fits. Here it seems not to, and the first line then breaks at the ellipsis. This is read from the patch and from the picture, not traced.

So this is a change on the fork, with a move of the pin, and not a change of a component.

## Done when

- [x] "Rental agreement, signed copy.pdf" in 96 pt at 13 pt text has a first line that ends at a word, and its cut on the second
- [x] A name whose first word alone is wider than the box still shows both its ends
- [x] One line, and a name that fits, are drawn as before
- [x] The behaviour part truncate-middle has these cases, on both architectures

## Log

- 2026-12-28T21:38Z assigned: t160-cursors
- 2026-12-28T21:38Z started
- 2026-12-28T21:42Z Traced: the longest head wins and a line may break after an ellipsis. Fork branch kit/t1603-clamp 2204e55264 (on 91a69c6a); kit branch kit/t1603-clamp c909ec827a has the patch and new cases; hosted job gh-52391639746 runs the part on the pin and patched.
- 2026-12-28T22:14Z First trial changed nothing: the head's first letters and the ellipsis still fit on line 1, since a line may break after an ellipsis. Now a word joiner follows the ellipsis where the cut is on the last line (fork f.. on kit/t1603-clamp). Trial gh-52397004030 running.
- 2026-12-28T22:46Z No word joiner: the last line is laid out with no break from its start (fork kit/t1603-clamp-2 59caf08a11, kit a3fadbd335). Trials gh-52401963632 (arm64) and gh-52401971381 (x86_64) running.
- 2026-12-28T23:04Z Proven by trial on both: part truncate-middle 45/0 with the patch, 41/4 on the pin (the rental and remote cases, light and dark); new cases also equal at scale 2. arm64 gh-52401963632, x86_64 gh-52401971381. 'Rental agreement, signed copy.pdf' in 96 pt at 13 pt is 'Rental' / 'a…d copy.pdf'; 'Remote Connection Manager' at 12 pt is 'Remote' / 'C…on Manager' (at 13 pt it does not fit and stays as before).
- 2026-12-28T23:04Z checked: "Rental agreement, signed copy.pdf" in 96 pt at 13 pt text has a first line that ends at a word, and its cut on the second
- 2026-12-28T23:04Z checked: A name whose first word alone is wider than the box still shows both its ends
- 2026-12-28T23:04Z checked: One line, and a name that fits, are drawn as before
- 2026-12-28T23:04Z checked: The behaviour part truncate-middle has these cases, on both architectures
- 2026-12-28T23:04Z Accepted for the 68th (fork 59caf08a11, kit a3fadbd335). For whoever takes the class next: with fewer than three letters before the cut, the end could give some up.
- 2026-12-28T23:45Z Correction: gh-52405085011 (arm64) and gh-52405108547 (x86_64), named as the proof of pin-2026-12-28h, ran the parts of the 67th's list: notices, questions, dock, paste-surfaces, wifi-question, several-surfaces, launcher, assistive, menus. They are green, and show that the pin builds and that those nine hold; they show nothing about this change, and the backend's tests did not run.
  - Its proof on the pin is gh-52410761618 (arm64) and gh-52410785553 (x86_64), with truncate-middle, truncate-fade, icon-grid, app-icons, table-columns, table-rows, place-keys, edge-fade and the backend's tests, not read yet, and the joint tree's whole run 52407135616.
- 2026-12-29T00:06Z pin-2026-12-28h (T1603) with the right parts, green on both processors: gh-52410761618 (arm64), gh-52410785553 (x86_64). truncate-middle and seven other parts, and the backend's 142 tests.
- 2026-12-29T00:07Z Pin h's own proof is read by the coordinator: green whole on both processors, truncate-middle 45 of 45. It is in the sixty-eighth's joint tree, and closes once that is on main.
- 2026-12-29T01:47Z blocked: Done; waits for the landing of the desktop's 68th build alone.
- 2026-12-29T03:19Z done

## Result

A long name over two lines breaks at a word, in the launcher and wherever a name is cut.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
