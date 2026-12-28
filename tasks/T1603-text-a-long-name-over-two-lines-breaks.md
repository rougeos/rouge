---
id: T1603
title: Text: a long name over two lines breaks at a word, and is cut only on its last line
status: in-progress
owner: t160-cursors
area: kit
created: 2026-12-26
updated: 2026-12-28T22:46Z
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

- [ ] "Rental agreement, signed copy.pdf" in 96 pt at 13 pt text has a first line that ends at a word, and its cut on the second
- [ ] A name whose first word alone is wider than the box still shows both its ends
- [ ] One line, and a name that fits, are drawn as before
- [ ] The behaviour part truncate-middle has these cases, on both architectures

## Log

- 2026-12-28T21:38Z assigned: t160-cursors
- 2026-12-28T21:38Z started
- 2026-12-28T21:42Z Traced: the longest head wins and a line may break after an ellipsis. Fork branch kit/t1603-clamp 2204e55264 (on 91a69c6a); kit branch kit/t1603-clamp c909ec827a has the patch and new cases; hosted job gh-52391639746 runs the part on the pin and patched.
- 2026-12-28T22:14Z First trial changed nothing: the head's first letters and the ellipsis still fit on line 1, since a line may break after an ellipsis. Now a word joiner follows the ellipsis where the cut is on the last line (fork f.. on kit/t1603-clamp). Trial gh-52397004030 running.
- 2026-12-28T22:46Z No word joiner: the last line is laid out with no break from its start (fork kit/t1603-clamp-2 59caf08a11, kit a3fadbd335). Trials gh-52401963632 (arm64) and gh-52401971381 (x86_64) running.
