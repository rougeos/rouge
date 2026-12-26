---
id: T592
title: CI: a cold x86_64 image build is 320 minutes of serial work; make it fit one run
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-26T04:47Z
---

## Goal

Measured in run 51143501673 (2026-12-22), the first x86_64 image job with nothing of its build in GitHub's cache but Node: the build step took 310 minutes, and one element was built at a time from start to end (556 builds, 320 minutes of build time in 326 minutes of wall time; nothing else was built during the kernel's 89 minutes).

Where the 320 minutes went: 155 on 54 freedesktop-sdk elements that its public cache does not serve (Mesa 23, glycin 13, a private systemd 9, the GStreamer Rust plugins 9, SPIR-V tools 8), 89 on the kernel, 69 on our own elements (bootc 30, the framework's module 16), 8 on Nvidia's modules. Node, when it is cold too, is 113 more: 433 minutes, over the 360 a hosted job may run.

A warm run is not affected: this is the cost of losing the cache, which happened once (T538). Since T567 a cut job keeps its work, so a cold main recovers over two runs. The question here is whether it should take one.

## Done when

- [x] It is known why one element is built at a time (a setting of ours, or the runner's four processors), with what two builders at once does to the kernel's time on a hosted runner
- [x] A proposal, with its measured or estimated cold time: the kernel, Node and freedesktop-sdk's missing elements each built in a job of its own that saves its entry, in parallel, before the image job; or larger runners for a cold run only, with their cost for the owner
- [x] Why 54 freedesktop-sdk elements are not served by its public cache is written down, with whether any of them could be

## Log

- 2026-12-25T21:26Z started
- 2026-12-25T21:26Z Two elements at once is tried on the image job, on the same tree as run 51845616253, whose first build of a branch took 1155 s on x86_64 and 1132 s on arm64, one element after the other (run 51850416736).
  - Why it was one at a time: a setting of ours since the first commit, and a trial of T084 in which three images composed side by side were slower. The image job composes one image now.
- 2026-12-25T22:00Z Two at once is faster, measured on the same tree: the build step took 1001 s instead of 1157 on x86_64 and 955 instead of 1132 on arm64. The image's own element took the same time in both runs (209 and 204 s), so the machines were alike.
  - Each element takes longer beside another (our services 1.3 to 1.9 times), the whole takes 13 to 15 % less.
  - One at a time was a setting of ours, never measured for compiled elements. What two at once does to the kernel's own time was not measured: that needs a cold run.
  - It goes to main with the next small build.
- 2026-12-25T22:25Z Two at once is green on its own branch (run 51854250778), where little had to be compiled: the build step took 292 s. It lands with T1562's full run.
- 2026-12-26T01:00Z Two at once is on main (full run 51866491629 green). What is left is the cold build: the kernel's own time beside another element, and the elements the public cache does not serve.
- 2026-12-26T04:38Z The kernel's own time with two elements built at once, on a hosted runner (run 51883979690): 74 minutes on x86_64 and 77 on aarch64.
  - With the kernel in the shared cache none of this is spent. It is paid once for each change of the kernel, on the branch, and once more on main.
- 2026-12-26T04:46Z What two elements at once does to the kernel, held against three runs of 2026-12-24 that built it one element at a time.
  - arm64: the kernel took 77 minutes beside other elements, 62 alone (twice the same). The whole build step was 95 minutes, against 84 and 85: about 12 % longer.
  - x86_64: 74 minutes beside others; 50, 66 and 87 alone. The hosted machines differ too much to say more. The whole step was 86 minutes, against 69, 94 and 119.
  - So where the kernel is built, two at once gains nothing and may cost a few minutes. Where it is not, which is nearly every run, it gains 13 to 15 %. It stays.
- 2026-12-26T04:46Z checked: It is known why one element is built at a time (a setting of ours, or the runner's four processors), with what two builders at once does to the kernel's time on a hosted runner
- 2026-12-26T04:46Z Proposal: no job of its own for the kernel, and no larger machine.
  - A job of its own would save at most what is built beside the kernel: 12 minutes on x86_64 and 17 on arm64, less the second job's own start. The kernel's build has changed three times since 2026-12-21.
  - After a loss of the whole cache, one element at a time took 433 minutes with Node, over the 360 that a hosted job may run. With two at once it is estimated at 270 to 375. If a job is cut, its work is kept and the next run ends it (T567).
  - What would help such a run most is the 155 minutes of freedesktop-sdk elements that its public cache does not serve: the last item.
- 2026-12-26T04:46Z checked: A proposal, with its measured or estimated cold time: the kernel, Node and freedesktop-sdk's missing elements each built in a job of its own that saves its entry, in parallel, before the image job; or larger runners for a cold run only, with their cost for the owner
- 2026-12-26T04:47Z Why freedesktop-sdk's public cache does not serve these elements, read from the log of run 51143501673.
  - 652 were asked for and 468 came. For 182 of the other 184, the cache still had the record of the element and no longer all of its files. Only two, both empty settings, had no record.
  - So the keys are right and nothing of ours is in the way: the cache lets go of files that are not asked for. Our own copy in GitHub's cache is the answer to it, and is there.
  - A move to a new release soon after it comes out finds the most. Written down in os/docs/ci.md, "The two limits".
- 2026-12-26T04:47Z checked: Why 54 freedesktop-sdk elements are not served by its public cache is written down, with whether any of them could be
- 2026-12-26T04:47Z done

## Result

Two elements are built at once, which makes a branch's first build 13 to 15 % faster. A build that has lost its whole cache is estimated to fit one job, or ends in the next run. The public cache cannot serve 184 elements because it has let go of their files; we keep our own copy.
