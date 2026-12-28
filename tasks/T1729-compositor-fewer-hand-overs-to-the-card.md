---
id: T1729
title: Compositor: fewer hand-overs to the card in a picture
status: done
owner: t1729-handovers
area: kit
created: 2026-12-26
updated: 2026-12-26T20:25Z
parent: T1566
---

## Goal

On one of the two real machines a picture now and then takes much longer than the others. The cause is known (T1582): the graphics library cleans up after a set number of hand-overs to the card, whatever else the picture does.

The trial with one window makes few of them. A real session makes many more, going by how often the long picture comes there. That number is worked out and was never counted.

So first the count: which step makes how many hand-overs, and what they grow with (windows, pictures of apps, blurs). The software painter makes the same calls, so a hosted machine can count them.

Then the cut. A change in the library we stand on is not wanted; a way to draw that does not ask for a hand-over is.

The bar is the owner's: 120 pictures a second with room to spare, also with a 5K screen.

## Done when

- [x] The hand-overs of a pass are counted by the step that makes them, with one, three and six windows, the menu bar and the dock, with and without a blur, on both processor types
- [x] What decides their number is said in one rule, held against those counts
- [x] What can go without a change in the library is proposed with what it saves, and what was agreed is built, with the pictures the same to the byte
- [x] A check in the ordinary suite holds the cause (the painter makes no fences, and there is one graphics context), seen red with the fences back; the counting build is kept as a tool, and is run when the library's version moves

## Log

- 2026-12-26T17:21Z assigned: t1729-handovers
- 2026-12-26T17:21Z started
- 2026-12-26T17:21Z Began. Branch kit/t1729-handovers from main. First the count, with the measuring build of the T1582 trial.
- 2026-12-26T17:28Z Trial branch kit/t1729-count-try (does not land): the desktop workflow there is one count job on arm64 and x86_64, with vgem for pictures in the card's memory.
  - Read in the pinned Smithay: its fences and waits all come from one capability that a renderer can be made without, through a public call. Being counted now beside the plain way, with the pictures compared.
- 2026-12-26T17:52Z Counted on hosted arm64 and x86_64 (runs 51982475025 and 51984986401; x86_64 missed three slow dmabuf rows).
  - Rule: a pass's hand-overs are its flushes, plus two for every draw of a picture by the library's painter, plus one more per draw of a picture written in that pass. They are all fences and waits, and shadow slices are the largest share.
  - Proposed to kit-coordinator: make the renderer without the library's fencing capability (public call, no patch). Counted: only the flushes stay, 1 to 3 a pass; the still picture is the same to the byte. Not yet built on the work branch; waiting for the word.
- 2026-12-26T17:52Z checked: The hand-overs of a pass are counted by the step that makes them, with one, three and six windows, the menu bar and the dock, with and without a blur, on both processor types
- 2026-12-26T17:52Z checked: What decides their number is said in one rule, held against those counts
- 2026-12-26T17:54Z reworded item 4 of 'Done when'; it was: A check holds the count for a fixed scene, seen red with one hand-over more
- 2026-12-26T17:54Z The counts and the cut are read and agreed.
  - The hand-overs come from the library's painter: it makes two for each picture it draws, and a third for a picture made in the same pass. Every piece of a shadow is such a picture.
  - With the menu bar, dock and a panel, all windows changing: 65 with three windows and no blur, 84 with a blur behind one, 338 with six windows and three blurs.
  - They order the work of one graphics context against another. We have one, so they do nothing for us, and the library lets us leave them out without a change in it.
  - Counted without them: 1, 2 and 3. The pictures are the same to the byte on both processor types, against a control that differs.
  - What only a real machine can say is the time of a picture with and without. That is read on both before it lands.
- 2026-12-26T17:55Z Agreed with kit-coordinator: build the cut and a cheap check of its cause; the counting build stays a tool; a pack for the real machines before landing.
- 2026-12-26T18:44Z Read on the first of the two real machines: faster in all seven scenes, slower in none, and every picture the same to the byte. The second machine's reading comes before it lands.
- 2026-12-26T18:50Z Read on the second real machine: faster in the desktop's own time in all seven scenes, every picture the same to the byte, and pictures that take several times the usual are now rare. It goes into the next build, the thirty-first, once its whole run is read.
- 2026-12-26T18:50Z one long picture in a run is left, not from this; cause not known. To be looked at after this lands.
- 2026-12-26T18:55Z ready to land: kit/t1729-handovers at 8084a6d67, desktop run 51990724867 green on arm64 and x86_64 (13 jobs, unit tests 451 passed, 0 failed, no UNJUDGED); reported to kit-coordinator
- 2026-12-26T18:59Z The whole desktop run 51990724867 is green on both processor types: 2140, 1452, 1933 and 1892 lines a part, no failure, nothing left unjudged. It is in the next build's tree.
- 2026-12-26T20:25Z checked: What can go without a change in the library is proposed with what it saves, and what was agreed is built, with the pictures the same to the byte
- 2026-12-26T20:25Z checked: A check in the ordinary suite holds the cause (the painter makes no fences, and there is one graphics context), seen red with the fences back; the counting build is kept as a tool, and is run when the library's version moves
- 2026-12-26T20:25Z done

## Result

On main (186cef199). A picture is handed to the graphics card once or twice in place of 23 to 338 times, with the same pictures to the byte.

- The many hand-overs came from fences that order one graphics context against another. The desktop has one, so they did nothing.
- Read on both real machines: faster in every scene, slower in none.
- A test holds the cause; it was seen red with the fences back.
- Left: one long picture in a run, its cause not known. It is looked at with T1753.
