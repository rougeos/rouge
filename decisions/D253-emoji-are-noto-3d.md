---
id: D253
title: Emoji are Noto 3D, in two picture sizes, drawn as large as on a Mac
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/02-desktop-environment.md
---

# D253: Emoji are Noto 3D, in two picture sizes, drawn as large as on a Mac

The system's emoji font is Noto 3D, Google's open set, under its own license (SIL Open Font License 1.1). We change the published font: it keeps the pictures of 48 and 96 pixels, leaves out the other two sizes, and corrects the numbers that say how large a picture is drawn and how high its line is. Our apps draw an emoji as close as possible to the size it has on a Mac.

**Status:** decided by the owner in task T131, in three answers between 2026-12-23 and 2026-12-27. The rule for the size is in the framework. The font is built for the test and development images first, and has not been seen on one yet.

## Context

A system needs an emoji font, or what a person types is an empty box. Rouge had Noto Color Emoji in its test images, as a stand-in. The question was whether to use an open set or to draw our own.

Nine open sets were compared beside Apple's, with 130 emoji at text sizes and large, light and dark. The current list has 3,963 emoji.

## The options

1. **Noto Color Emoji.** Complete, and new emoji come within weeks of each release of the standard. A small vector font. Its look is flat. Recommended at first.
2. **Noto 3D.** Just as complete, and of the open sets the closest to the depth of Apple's. It exists only as pictures, in files of 36 to 229 MB. Chosen.
3. **Twemoji.** The easiest to read at text sizes. It follows the standard by two to eight months, and there is no font of it: we would build one.
4. **Fluent.** Under the MIT license, as this repository is. About one emoji in five is missing, country flags among them, and it has not moved since 2023.
5. **OpenMoji.** Share-alike, and its own font draws about a quarter of its combined emoji wrongly in a web view.
6. **Our own.** 1,923 drawings before skin tones, and up to 160 more each year.

For the size of the pictures there were three ways: 48 and 96 pixels (58 MB), 64 and 128 (about 89 MB), or sizes made for our own text (about 70 MB). In text the first two look alike.

## The owner's answers

On the set, 2026-12-23:

> Noto 3D: I want to see it rendered in our apps and its size in the image first

After seeing it in our apps, on the pictures, 2026-12-23. The question said that the answer is also a yes to a modified font under its own license in the image:

> 48 and 96 px pictures (58 MB), and try the sharper shrinking

On how large an emoji is beside text, 2026-12-27:

> As close as possible to Mac size is what we're aiming for.

## Why

- The owner asked to see the set in our apps before choosing, and gave no reason in words. What the comparison had said for it: of the open sets it is the closest to Apple's, and it is complete.
- 48 and 96 pixels are the closest of the published sizes to what our text needs, in the smallest file. Other sizes later change the font alone, and nothing in an app.

## What it costs, and what follows

- **Data under another license than ours.** The repository is MIT ([D122](D122-mit-license.md)). The font is in the image alone, with its license and a notice that says what we changed. The license reserves no font name. Noto is a trademark of Google Inc., and the notice says that Google did not make this version.
- **The repository holds no font file.** The build takes the published one, pinned, and makes ours from it.
- **The published font cannot be used as it is.** One widely used toolkit cuts off the lower part of each emoji, and another makes a line of small text many times too high. The corrected numbers mend both.
- **58 MB in the image,** where the vector font takes about 5.
- **An emoji taller than about 41 points on a sharp screen is a little soft,** since its picture is stretched.
- **The size takes a change to our renderer,** which we carry along at each of its moves: 1.25 times the text's size up to 16 points, then falling to the text's own size at 24. The filter that shrinks a picture is sharper too.
- **Apps of other makers and web pages** get the font, but not the rule. In small text an emoji is smaller there than in our own apps.

## Open

- Whether we draw a set of our own one day, or redraw the faces and hands on top of this one.

## Links

- [emoji-size.md](../kit/docs/proposals/emoji-size.md): the rule for the size, and what was measured
- [D232](D232-rouge-system-the-interface-font.md): the interface font
- [D147](D147-systemwide-emoji-picker.md): the emoji picker
