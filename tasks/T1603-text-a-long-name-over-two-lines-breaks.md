---
id: T1603
title: Text: a long name over two lines breaks at a word, and is cut only on its last line
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T10:20Z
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
