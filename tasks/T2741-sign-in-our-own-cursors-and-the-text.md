---
id: T2741
title: Sign-in: our own cursors, and the text cursor over the password field
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-29, of the first start of the M1 laptop (image 28, the desktop's 72nd build): "Cursor is not correct." "Cursor doesn't change above input."

At sign-in only the program that draws that screen runs. The program that paints our cursors does not, so the compositor draws its plain built-in arrow for every shape.

Our cursors are also on the image as an ordinary cursor theme. The compositor can take them from there whenever nothing paints them.

## Done when

- [ ] At sign-in, in first setup and on the locked screen the pointer is our own arrow, and our text cursor over the password field, at scales 1, 1.5 and 2
- [ ] The same holds in a desktop whose painter has died
- [ ] Seen on the M1 laptop

## Log

- 2026-12-30T07:08Z started
- 2026-12-30T07:13Z Both causes confirmed by reading; checks being run on hosted arm64. Cause 1: with only the sign-in screen's program running, the compositor drew its built-in arrow for every shape. Cause 2: the password field takes no pointer on that screen (only the elements that ask do), so the program never named a text cursor.
  - Both parts are written on kit/t2741-cursors.
- 2026-12-30T09:10Z Takes over. The two green-looking jobs at the head hold a failed check: a press on the sign-in password field gives it a blinking caret. Repairing that.
- 2026-12-30T09:11Z Head e24192d986: a press on the password field now stops at the text cursor's area. Checking sign-in, the locked screen and a screen with no painter on a hosted job.
- 2026-12-30T09:54Z At e24192d986: sign-in check 40 pass, red without the new repair; locked screen check 43 pass; pictures at scales 1, 1.5 and 2 in build/t2741/. There is no first setup program on the image yet; its way of running (no painter) is covered by the compositor step.
- 2026-12-30T10:31Z Done on kit/t2741-cursors at e24192d986. Not landed, not seen on the M1.
- 2026-12-30T10:31Z Read by the coordinator at e24192d986, with its pictures at three scales: right, and in Build 81.
  - Where nothing paints our cursors, the compositor takes them from the theme on the image.
  - The text cursor is over the password field, at sign-in and on the locked screen. Its button keeps the arrow.
  - Left: the laptop itself, and first setup once its program is on the image.
- 2026-12-30T11:13Z The full desktop run of Build 81 was red in the cursor check on both processors: the check ended every painter on the machine, also those of the steps beside it, and then counted three. It now ends its own alone (44c54048c3). The cursors themselves were right.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
