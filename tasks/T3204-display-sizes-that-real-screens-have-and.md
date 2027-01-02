---
id: T3204
title: Display: sizes that real screens have, and 1440x900 as the default on the M1 Air
status: in-progress
owner: t3204-real-sizes
area: kit
created: 2027-01-02
updated: 2027-01-02T08:16Z
parent: T2901
---

## Goal

The M1 Air's display is 1440x900 from the first start, for everybody, and Settings has a list of such sizes to offer.

The owner, 2027-01-02, answering T2901: "for now, let's design our settings around shrink, with each size matching a real world resolution that we then shrink to the physical display." And: "I haven't fully decided between exact scaling vs shrink, so let's keep both possible".

- The list of sizes, by the screen's shape
- The default on the M1 Air
- The locked screen, which is drawn for a size slightly off and then scaled

The page in Settings itself is designed in T372. Recorded as D285.

## Done when

- [ ] A screen is offered a short list of sizes, from larger text to more space, each a resolution real screens have and of the screen's own shape; the compositor gives the list and Settings can read it
- [ ] With nothing chosen, the M1 Air's panel is exactly 1440x900 in every account and at the sign-in window; every other screen keeps the default it has
- [ ] The locked screen is drawn for the very size in use, with nothing scaled a second time
- [ ] Drawing at the exact scale can still be chosen, and its checks pass
- [ ] Checked on both processors, and looked at on the M1 Air

## Log

- 2027-01-02T07:49Z started
- 2027-01-02T07:49Z Started on kit/t3204-real-sizes: the list of sizes first, then the default, then the locked screen. The locked screen needs only to be told the scale windows are told; the cover and the way it is composed stay as they are.
- 2027-01-02T07:49Z started
- 2027-01-02T07:56Z Built the list, the default and the locked screen (three commits, head 0b1cee1f03). The list passed its unit tests and clippy on arm64. Now on hosted runners, both processors: the lock, size and scale steps, unit tests, and the new checks against the old code.
- 2027-01-02T08:02Z My push started a whole desktop run on the branch, which was not wanted yet: cancelled it (run 53268955652). Later pushes carry [skip ci].
- 2027-01-02T08:05Z Head 1d47dd0c23. First round on hosted runners: unit tests 858 passed on both processors; clippy found one needless conversion, fixed. Lock, size and scale steps green on x86_64; on arm64 one line of my new check read the kept file too early, fixed. The new checks fail on the old code as they should. Running again on the head.
- 2027-01-02T08:15Z Done on kit/t3204-real-sizes at 1d47dd0c23, waiting for the coordinator to read and land. Green on hosted runners, both processors: 858 unit tests, clippy, the lock, size and scale steps. The new checks fail on the old code. Not yet: the whole desktop run, and a look on the M1 Air.
- 2027-01-02T08:16Z Source read by the coordinator (1d47dd0c23): accepted, with one change. The default of 1440x900 reached 13.4 inch laptop panels too; D285 gives it to the M1 Air's screen only, so it is narrowed to 13.3 inch panels of 2560x1600. Another laptop with that very panel gets it too, as a screen is told by its pixels and its size.
  - Targeted checks pass on both processors: unit tests 53269849792 and 53269856407, lock and exact size 53269932342 and 53269939084, scales and screens 53269880634 and 53269887576.
  - Next: main merged in, the whole desktop run, then a look on the M1 Air.
- 2027-01-02T08:16Z Narrowed the default to the M1 Air's panel: 226 to 229 pixels an inch, so a 13.4 inch panel keeps its own (coordinator's word). Main merged in. Pushing so that the whole desktop run starts, with unit tests, clippy and plain-check beside it on both processors.
