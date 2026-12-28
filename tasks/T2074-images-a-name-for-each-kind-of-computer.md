---
id: T2074
title: Images: a name for each kind of computer, or one name with a mark behind it
status: done
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-28T14:02Z
parent: T1877
---

## Goal

Decide how the images for different computers are named where they are published: a name for each kind of computer, or one name with a mark behind it.

The owner asked for it on 2026-12-27, through the Mac's coordinator: why the Mac's image is `rouge-dev:apple` and not `rouge-apple-dev`, what speaks for each, and the same for Nvidia.

Nothing for the Mac is published yet, so this is the cheapest moment to choose. The first publication (T1877) waits for the answer.

## Choice

Should each kind of computer have an image name of its own?

An image's address has two parts: a name, and a mark behind a colon. Today we publish `rouge-dev`, for PCs and for ARM computers in general. For the Mac I had planned the same name with a mark: `rouge-dev:apple`. You asked why it is not `rouge-apple-dev`.

My answer: I took the way with the least to set up, and I now think a name of its own is better.

What speaks for a name for each kind (`rouge`, `rouge-nvidia`, `rouge-apple`, and for development `rouge-dev`, `rouge-apple-dev`):
- It is safer. A computer checks our signature before it takes an update, and the signature covers the name but not the mark. With names, a Mac refuses an image that was made for a PC. With marks, both pass as "one of ours".
- Versions stay simple: `rouge-apple-dev:1.2026…` in place of `rouge-dev:apple-1.2026…`.
- It is the pattern we already planned for Nvidia, where `rouge-nvidia` is a name of its own.

What speaks against it:
- Each new name is one more page on GitHub, and one more line in the list of names a computer trusts.
- A new name may start as private. Then you would have to make it public once, with one click.

What makes no difference:
- Download size. Parts that two images share are recognized by their content, whatever the name. Going from `rouge` to `rouge-nvidia` fetches only the parts that differ: 84 of 94 were the same when we measured it.
- Cost. Public images are free on GitHub.

Nvidia needs no development image of its own: `rouge-dev` for PCs already carries Nvidia's driver.

If you say yes, I change it before the Mac's first image goes out. No Mac follows the old name yet, so nothing has to move.

1. Yes: a name for each kind of computer, with rouge-apple-dev first (Recommended)
2. No: one name with a mark behind it, as planned (rouge-dev:apple)

Lean: 1

## Answer

- 2026-12-28T05:40Z option 1: Yes: a name for each kind of computer, with rouge-apple-dev first (Recommended)

## Done when

- [x] The owner has chosen
- [x] The names are in the publishing, the signature rule, the updater and the documents, before the Mac's first publication

## Log

- 2026-12-27T13:42Z asked: Should each kind of computer have an image name of its own? An image's address has two parts: a name, and a mark behind a colon. Today we publish `rouge-dev`, for PCs and for ARM computers in general. For the Mac I had planned the same name with a mark: `rouge-dev:apple`. You asked why it is not `rouge-apple-dev`. My answer: I took the way with the least to set up, and I now think a name of its own is better. What speaks for a name for each kind (`rouge`, `rouge-nvidia`, `rouge-apple`, and for development `rouge-dev`, `rouge-apple-dev`): - It is safer. A computer checks our signature before it takes an update, and the signature covers the name but not the mark. With names, a Mac refuses an image that was made for a PC. With marks, both pass as "one of ours". - Versions stay simple: `rouge-apple-dev:1.2026…` in place of `rouge-dev:apple-1.2026…`. - It is the pattern we already planned for Nvidia, where `rouge-nvidia` is a name of its own. What speaks against it: - Each new name is one more page on GitHub, and one more line in the list of names a computer trusts. - A new name may start as private. Then you would have to make it public once, with one click. What makes no difference: - Download size. Parts that two images share are recognized by their content, whatever the name. Going from `rouge` to `rouge-nvidia` fetches only the parts that differ: 84 of 94 were the same when we measured it. - Cost. Public images are free on GitHub. Nvidia needs no development image of its own: `rouge-dev` for PCs already carries Nvidia's driver. If you say yes, I change it before the Mac's first image goes out. No Mac follows the old name yet, so nothing has to move. (1: Yes: a name for each kind of computer, with rouge-apple-dev first (Recommended); 2: No: one name with a mark behind it, as planned (rouge-dev:apple))
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:40Z answered: option 1 (Yes: a name for each kind of computer, with rouge-apple-dev first (Recommended))
- 2026-12-28T05:43Z priority: cleared
- 2026-12-28T06:13Z Built on base/image-names (20aa62840): rouge-apple-dev with latest, version and commit; policy and registries entry per name; updater, publishing, tags and documents.
  - Running: the rehearsal by hand (run 52237444918) and the [image] [dev] push (run 52237446835).
  - Seen on a local registry: the other kind's image is refused; still refused with matchRepository removed (the default rule compares the repository too); taken only by a rule that maps one name onto the other.
- 2026-12-28T06:30Z checked: The owner has chosen
- 2026-12-28T06:32Z The change is read whole by the coordinator and accepted. Its rehearsal and its image run decide when it goes into the seventeenth joint branch.
- 2026-12-28T09:58Z Run 52237446835: the x86_64 image, its products, lint and disk are green (06:12Z to 08:02Z); the ARM image is still building. Run 52237444918, the rehearsal under the new name, is still building the Mac's image.
- 2026-12-28T10:53Z Both runs stopped on the time limit, with main's ARM caches gone: the ARM image after 162 minutes (its caches were saved; started again), the Mac's image after 275 (to start again after that one). The rehearsal that shows the two refusals has not run yet.
- 2026-12-28T12:02Z The generic ARM image build of the rehearsal passed on its second attempt (run 52237446835), dev tag included. Started the second attempt of the variant's run (52237444918), which had timed out on a cold cache.
- 2026-12-28T13:51Z The rehearsal (run 52237444918) shows both refusals: each kind's image asked for under the other's name is refused.
- 2026-12-28T13:51Z Run 52237444918: refused, an image signed for rouge-apple-dev asked for as rouge-dev; and an image signed for rouge-dev asked for as rouge-apple-dev.
- 2026-12-28T13:51Z checked: The names are in the publishing, the signature rule, the updater and the documents, before the Mac's first publication
- 2026-12-28T13:56Z checked: The names are in the publishing, the signature rule, the updater and the documents, before the Mac's first publication
- 2026-12-28T13:56Z On main with the seventeenth joint branch: the Mac's development image is rouge-apple-dev. Its first publication is T1877.
- 2026-12-28T14:02Z done

## Result

On main with the seventeenth joint branch (c7099415f). The Mac's development image is rouge-apple-dev, and each computer refuses the other's image by its signed name: both refusals seen in run 52237444918.
