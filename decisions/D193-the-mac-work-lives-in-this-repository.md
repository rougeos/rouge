---
id: D193
title: The Mac hardware work lives in this repository, its kernel patches in a folder under the GPL; notes on Apple's interfaces stay in a private repository
status: refined
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D195]
refines: [D122, D177, D186]
specs:
  - specs/28-hardware-profiles.md
---

# D193: The Mac hardware work lives in this repository

> **Refined the same day by [D195](D195-the-mac-kernel-lives-in-a-fork-of-our-own.md):** the kernel patches do not come into this repository after all. They live as commits in a kernel fork of our own, and there is no folder under the GPL here. What this record says about `hardware/apple/kernel/` and about vendoring the kernel's patches is kept below as it was decided, and no longer holds. The rest stands.

The work that makes Rouge run on Apple Silicon Macs moves into this repository, in a top-level folder `hardware/apple/` that its own coordinator owns. Its kernel patches come too, in a folder of their own under the GPL. Its written notes on how Apple's hardware interfaces behave do not: they stay in a private repository and are never put in a public one.

**Status:** decided on 2026-12-21 by the owner, answering task T302.

## The decision, in the owner's words

Three calls were put to the owner, and answered in this order:

> "1. Let's move the patches here too, in a dir with GPL license of course. 2. Yes, let's move to the folder you suggest. 3. These can remain in a new rougeos/wire-specs private repo, never in the public repos."

"The folder you suggest" is what the question had proposed: a top-level folder `hardware/apple/` owned by the Mac work's coordinator, a fourth area `mac` on the task board with that coordinator, and the decision numbers D300 to D399.

## Context

Support for Apple Silicon Macs was started as a separate project, with its own coordinator and its own repository. [D177](D177-hardware-variants-in-our-tree.md) made a hardware variant a build option of our image, with its element files in this repository and "its source work in its own project, fetched by pinned ref". [D186](D186-hardware-variants-the-owners-calls.md) said that project's kernel work may be public and that its coordinator owns its folders here.

That left the work in two places, and three things undecided: the licence (this repository is MIT, [D122](D122-mit-license.md); patches to the Linux kernel are GPL), where the Mac work's own programs, tests and notes go, and whether its notes on Apple's undocumented interfaces may be public.

The same day the owner asked the base system's coordinator for its opinion: is there a large benefit to having the Mac code here, against a separate repository that pulls this one and builds its own image with additions? And is that other repository a fork of the kernel?

It is not a fork. Read on 2026-12-21, it holds about 157 patch files and a few kernel driver sources in Rust (1.2 MB in all), the project's own Rust programs, its specs, tools, validation suite and observations, and no Linux source tree: the kernel is an upstream base with those patches applied.

## Options considered

For the work as a whole:

- **A separate repository that pulls this one and builds its own image.** The model a third party would use. For our own Mac support the coordinator saw these costs: the product's signing keys would have to live in a second build system (a variant is sealed with the product's keys, D186); that repository could not read this one's build cache, so it would rebuild our elements cold each time it moved its pin of us (measured here: 84 minutes for a kernel, 59 to 110 for Node); a change of ours that breaks the Mac image would be found when the pin next moved, not in the run of that change; a change that crosses the line between the two (the keeper of the machine's secret, the boot files, the sound service) would be two changes in two places; and a Mac would follow an image published by a second pipeline with its own rules.
- **Here.** One build, one place for keys, one run that tests both, one delivery path. Its costs are under "What it costs".

For the kernel patches:

- **They stay in the Mac project's public repository,** and only our build recipe, which is MIT, lives here. The coordinator's first lean, for three reasons: one licence in this repository; a kernel tree is large; a patch series is easier to keep current in a tree than as files. The second and third reasons rested on the belief that the other repository was a fork of the kernel, which it is not.
- **They come here, in a folder marked GPL.** The kernel's patches, its configuration and its build recipe then change in one commit, with no pin between two repositories to keep in step. Chosen.

For the notes on Apple's interfaces:

- **Public, beside the code.** Not chosen.
- **Only what the code needs to be read, in comments and short documents beside it; anything longer private until the owner has looked at one.** The coordinator's lean.
- **A private repository, never a public one.** Chosen.

## Why

The owner gave the three answers above and no reasons with them; none is added here. The opinion the coordinator had given that morning is in "Options considered", marked as the coordinator's.

## What it means in practice

- **The folder.** `hardware/apple/` holds the Mac work: its programs, its hardware profiles and tunings, its tools and its hardware test suite. Its coordinator owns it. The variant's element files stay where D177 put them (`os/elements/variants/<name>/`, `os/files/variants/<name>/`), because they are part of the image's build.
- **The patches.** `hardware/apple/kernel/` holds the kernel patches and kernel driver sources. It is the one folder of this repository under the GPL: it carries the GPL's text in a licence file of its own, each file names its licence, and the working rules (`AGENTS.md`) name the folder as the exception to the repository's MIT licence. Nothing is copied from that folder into the rest of the repository.
- **The notes.** Descriptions of Apple's undocumented interfaces, and the observations they are written from, are kept in a private repository (the owner named it `rougeos/wire-specs`) and are never put in this repository or any other public one: not in a file, a comment that reproduces them at length, a commit message, a task or a decision record. Code and its ordinary comments are not such notes.
- **The area.** A fourth area, `mac`, on the task board, with the Mac work's coordinator. Its decisions are numbered D300 to D399 and its questions Q300 to Q399.
- **Landing** is unchanged from D186: the Mac work's coordinator pushes to a work branch, and the base system's coordinator merges it when the build is green. A piece that runs with privilege, or that any local process can reach, is read by two outside reviewers before it merges, like every such piece.
- **What does not move:** the kernel's full history, the Mac project's working folders, its raw observations, and its day-to-day bring-up. The old repository had 467 commits; a landing on `main` here costs a run of about an hour, so what lands is the settled state, at milestones.
- **A service that is not specific to one maker** (the speaker processing of [D192](D192-sound-tuned-per-hardware.md) is the first case) is an OS service under `os/services/`, with each maker's profiles under its hardware folder. This placing is the base system's coordinator's, as part of organizing its part of the repository, and not one of the owner's three answers.

## Added by the owner the same day: no other repository in the build

The Mac work's plan for its first landing named, as the base its patches apply to, a kernel repository of its own project. The coordinator asked whose it was and whether it carried changes. The owner answered before the Mac side did:

> "As much as possible, I'd rather not depend on other repos for our build. We can vendor these changes if possible."
>
> "(As long as we make a note to update from time to time)"

So the Mac variant's kernel is the upstream kernel release, fetched and pinned as our own kernel's is, with every change the Mac work carries on top of it vendored as patch files in `hardware/apple/kernel/`. No repository of the Mac project, and no third party's fork, is an input of the build. Bringing the vendored patches up to date with their sources is done from time to time, each time as a task on the board. "If possible" is the owner's: if the changes turn out too large to carry as files, that is reported to the owner with the measurement, and not decided by a coordinator.

The owner's first sentence is wider than the Mac kernel. It is recorded in the working rules in the owner's words; where it bears on another part's existing dependency, that part's coordinator raises it with the owner.

## What it costs

- **Two licences in one repository.** A reader, and a tool that reads licences, must see that one folder differs. The rule that nothing is copied out of it has to be kept by review.
- **Load on shared limits.** A variant's kernel and image add jobs and cache to what every team shares (60 jobs at once, a cache with a paid part). The variant builds when its inputs change, not on every push.
- **One more team landing through the base system's coordinator,** who becomes a possible bottleneck for the Mac work.
- **Hardware code can break `main`.** The variant's job is separate from the jobs the lab tag requires, which limits what a Mac-only fault can hold up.
- **The private notes are a second place to keep in step** with the code they explain, and a public reader will meet code whose explanation is not public.

## What it changes in earlier decisions

- [D122](D122-mit-license.md): the repository stays MIT, with one folder under the GPL.
- [D177](D177-hardware-variants-in-our-tree.md): for the Mac variant, the source work is no longer "in its own project, fetched by pinned ref" for the patches; they are files here, applied to the upstream kernel release, which is fetched by a pinned ref like our own kernel's; no other repository is an input.
- [D186](D186-hardware-variants-the-owners-calls.md): "its coordinator owns its folders here" now has its folder, its area and its number range.

## Links

- Hardware profiles and variants: [specs/28-hardware-profiles.md](../specs/28-hardware-profiles.md)
- The guide for a project that brings a variant: [os/docs/hardware-variant.md](../os/docs/hardware-variant.md)
