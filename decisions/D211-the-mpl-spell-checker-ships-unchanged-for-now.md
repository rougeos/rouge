---
id: D211
title: The spell checker under MPL-2.0 ships unchanged in the framework's module for now, and is replaced by our own later
status: decided
date: 2026-12-21
decided_by: owner, choosing the desktop coordinator's recommended option
supersedes: []
superseded_by: []
refined_by: [D216]
specs:
  - kit/docs/proposals/framework-on-the-image.md
---

# D211: The spell checker under MPL-2.0 ships unchanged for now

The framework's native module on our image is built with the renderer's spell checker,
`spellbook` 0.4.2, which is under the Mozilla Public License 2.0, used unchanged, so text fields
on our OS check spelling now. It is to be replaced by a spell checker of our own later.

**Status:** decided on 2026-12-21 by the owner, answering the question on task T257. It answers
Q71 (are MPL-2.0 dependencies acceptable?) for this one crate only; Q71 stays open in general.
The module carries it from the push that follows this record (`kit/node-host.bst`); until then
the image's module was built without it.

## Context

The renderer under our framework has a spell checker for text fields on Linux: `rune-spell`,
whose engine is the crate `spellbook` 0.4.2, a Hunspell-compatible checker written in Rust (about
10,500 lines in one crate, with one small dependency). It sits behind the renderer's `hunspell`
feature. Every other crate compiled into the module (about 290) is under MIT, Apache-2.0, BSD,
Zlib, Unicode or a similar permissive license; `spellbook` is the only MPL-2.0 one. The project's
own license is MIT ([D122](D122-mit-license.md)).

While the question was open, the image's module was built with that feature off, and its build
failed if any MPL-2.0 or GPL-family crate was compiled in, so text fields on our OS did no spell
checking. On macOS the framework uses the system's checker and was not affected.

The question was first put as a license question (Q71: "MPL-2.0 dependencies are fine when used
unchanged", "keep it off for now; decide MPL later", or "no MPL-2.0: find or write another spell
checker"). The owner answered with questions of their own: "How big of a component is it? Can we
re-create a spellchecker with international support? We might want to own that component in the
long run anyway so that we can make improvements, no?" The coordinator answered: it is small;
the engine is the easy part and an engine of our own that matches on the major languages,
proven against word lists, is about two to three weeks of one agent; the long tail is hard
(compounding in German, Hungarian or Finnish, and languages written without spaces); our own
engine should read the same Hunspell dictionaries; owning it changes neither the dictionaries'
own licenses nor the fact that it is not one of the pieces others are waiting for. The question
was then put again as the choice below.

**Correction, 2026-12-21, the same day.** Two sentences above say more than was true. The
checker was compiled into the module, but no text field of ours used it: the renderer's field
checks spelling only when it is built with checking asked for, which is off by default, and our
backend never asked, on Linux or on macOS. So before and after this decision our fields marked no
misspelled word; "text fields on our OS did no spell checking" was true with the feature on as
well, and "on macOS the framework uses the system's checker" should read "the renderer would use
the system's checker there". This was found while reading the code for autocorrect (T314); turning
checking on in text fields is T317. The decision itself, and the license reasoning, are unchanged.

## Options considered

As they were put on T257:

1. Use the existing one unchanged now, replace it with our own later (recommended): spell
   checking on now.
2. Keep spell checking off until our own engine exists; write it after the first desktop pieces.
3. Write our own now, ahead of other work.
4. Use the existing one and do not plan our own.

## The decision, in the owner's words

Owner, 2026-12-21, answering T257: "option 1: Use the existing one unchanged now, replace it with
our own later (recommended): spell checking on now".

## Why

The owner gave no reason beyond choosing; their earlier question says they expect to want to own
this piece "in the long run anyway so that we can make improvements".

The recommendation's reasons (the desktop coordinator's, not the owner's): spell checking works
now at no engineering cost; used unchanged, the crate puts no obligation on our own code; an
engine of our own is worth having (suggestion quality, speed, a personal dictionary, language
detection per paragraph, later grammar) but no one is waiting for it, so it belongs after window
frames and the first desktop pieces.

## Costs and consequences accepted

- **An MPL-2.0 dependency beside the project's MIT code.** MPL-2.0 is copyleft per file, and only
  for the files it covers. For a dependency we do not change, it asks this of us when we
  distribute it inside the module (sections 3.2 to 3.4):
  - that its source code form be available, and that whoever gets the module be told how to get
    it, at no more than the cost of distribution;
  - that its license and notices stay with it;
  - and nothing of our own code: the module, a "Larger Work", may be under our terms as long as
    they do not take away anyone's rights to that crate's source.
  If we ever change one of its files and distribute the result, that file's changes must be
  published under MPL-2.0.
- **How the image meets this.** `kit/node-host.bst` installs the crate's license and a `SOURCE`
  note under `/usr/share/licenses/rouge-kit/crates/spellbook-0.4.2/`: the published archive on
  crates.io, its SHA-256 as `kit/Cargo.lock` pins it, its project's address, and this repository.
  Cargo checks every vendored file against the crate's published checksums, so a changed copy
  would not build. The build still fails on any other MPL-2.0 or GPL-family crate: a second one
  is a new decision. Pointing at the published archive, rather than shipping the source on the
  image, is our reading of "available by reasonable means" for an unchanged file; it has not
  been checked by a lawyer.
- **Where it ships.** The module is on the TEST/dev image only for now (it is on the product
  image's absence list), and that image is published for anyone as `rouge-dev`
  ([D189](D189-the-dev-image-is-published-as-rouge-dev.md)), so this is distribution.
- **A replacement to write later**, about two to three weeks of one agent by the coordinator's
  estimate, with the hard cases (compounding, languages without spaces) left for after.

## What stays open

- **Our own engine:** placed after window frames and the first desktop pieces; not yet a task.
- **The dictionaries' licenses.** The spell checker reads Hunspell dictionaries, which are data
  files with licenses of their own. The images (product and TEST/dev alike) already carry
  freedesktop-sdk's `components/dictionaries.bst` (LibreOffice's set, by its notices): 63 languages, about 280 MB,
  under `/usr/share/locale/<language>/hunspell`, linked from `/usr/share/hunspell`, with their
  notices under `/usr/share/licenses/freedesktop-sdk/dictionaries`. Those notices name GPL, LGPL,
  MPL, BSD, MIT, Apache, CC-BY-SA, LPPL and public-domain terms, mixed with those of the
  hyphenation and thesaurus data beside them; which license covers which dictionary file has not
  been read one by one. This decision adds no dictionary. Which dictionaries the product image
  should carry, and its 280 MB, are open.
- **Q71 in general:** other MPL-2.0 dependencies (the dev-mode tooling's CSS package; Firefox's
  CSS engine, should it be chosen) are still each the owner's call.

## What changed since (2026-12-22)

This is a note of fact, not a change of the decision.

The renderer update of 2026-12-22 (task T042, on the image since the desktop's pin of that day)
removed `spellbook` from the build. The renderer's own project replaced it with a spell checker
of its own, `rune-hunspell`, which it declares MIT. So the framework's module on the image
compiles in no MPL-2.0 crate any more, the exception this record grants is not in use, and the
module's build again fails on any MPL-2.0 or GPL-family crate that has no permissive
alternative.

Two things are not settled by that:

- Whether the new checker is its own work. Its sources cite "parity with `spellbook`" in places,
  and a comparison with `spellbook`'s source was not made
  ([the reading of that update](../kit/docs/renderer-upstream/2026-12-21.md)). If it turned out
  to be a port, the position would be the one this record already accepted: MPL-2.0 code used
  unchanged, with its source public.
- The second half of the decision, a spell checker of our own later. It was decided when the
  engine was a third party's crate under MPL-2.0; whether it is still wanted now that the engine
  is the renderer's own is the owner's to say, and has been asked.

## Supersedes and superseded by

Supersedes nothing. Answers Q71 for `spellbook` only.

## Where the detail lives

- [kit/docs/proposals/framework-on-the-image.md](../kit/docs/proposals/framework-on-the-image.md):
  how the framework reaches the image, and the license check of the module.
- `os/elements/kit/node-host.bst`: the build with the spell checker and the license step.
- Task T257: the question as it was put, the owner's questions and the answer.
