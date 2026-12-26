---
id: T1157
title: Updates: GStreamer's list of plugins can keep an old entry
status: done
owner: small-faults
area: os
created: 2026-12-24
updated: 2026-12-25T23:58Z
parent: T1147
---

## Goal

GStreamer keeps a list of its plugins in each person's cache folder and compares each plugin's date and size. Every file of our images has the same date, so after an update a changed plugin of the same size keeps its old entry.

Seen in a trial for T1147, not on a real computer. New plugins and plugins of another size are noticed. The way out is there since T1147: a date that follows from the file's content, put into the layer by the same step.

## Done when

- [x] A plugin changed by an update, with the same size, is read anew by a person who has an old list
- [x] Two builds of the image are still the same

## Log

- 2026-12-25T07:15Z assigned: small-faults
- 2026-12-25T07:16Z started
- 2026-12-25T07:19Z Done on base/small-faults: the step that dates font folders now dates GStreamer's plugins too (renamed content-dates.py); the image lint checks both.
  - Tried with the dev image's GStreamer: a plugin with other content and the same size keeps its old entry with one date for all, and is read anew with dates from content.
  - Not seen yet: a whole image built with it, so two builds being the same is shown only by the dates coming from content alone. The first update will fetch the layers with plugins once (size not measured).
- 2026-12-25T07:19Z checked: A plugin changed by an update, with the same size, is read anew by a person who has an old list
- 2026-12-25T07:45Z Two builds with the same plugin dates: not built twice here; the repro check on main covers it after the landing (coordinator).
- 2026-12-25T08:13Z The first run is green (51749500917), read by the OS coordinator. It goes to its full run together with the desktop's next version (T1533).
- 2026-12-25T08:15Z Test run 51749500917 passed: 223 plugins' dates checked against content on both architectures, 0 wrong.
- 2026-12-25T09:27Z On main with run 51753638440: every plugin's file has its content's date (223 plugins, none wrong, in every image). What is left is the check that two builds are the same, which main's daily check makes.
- 2026-12-25T11:07Z blocked: Its repair is on main. The last item is read from the nightly check that two builds are the same, which starts at 18:17Z on 2026-12-25.
- 2026-12-25T23:58Z unblocked
- 2026-12-25T23:58Z checked: Two builds of the image are still the same
- 2026-12-25T23:58Z done

## Result

The scheduled check on main (51861419474) built the generic, the TEST and the Nvidia image again: each is identical to the first, plugins included. The element planted to differ was found, so the check sees a difference.
