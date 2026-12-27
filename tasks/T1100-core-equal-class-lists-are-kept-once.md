---
id: T1100
title: Core: equal class lists are kept once
status: done
owner: t102-quick-look
area: kit
created: 2026-12-23
updated: 2026-12-24T07:44Z
---

## Goal

What an element was sent is kept for later changes, and half of it is class lists that are equal. The count of T566 found 1.8 MB of it in the Tasks app and about 4 MB in a canvas entry.

Equal class lists are kept once, as sent and as decoded, in a window's own tree. The styles they make are shared the same way, which T566 does for a list's rows only.

After T566, on what it leaves.

## Done when

- [x] The count before and after, for Tasks, Files and one canvas entry, and private memory measured on both architectures
- [x] Commit and frame times by turns: none slower beyond its noise
- [x] A change on one element never shows on another with the same classes: a check, seen to fail first

## Log

- 2026-12-24T00:32Z started
- 2026-12-24T00:34Z Begun with the page: is it still worth doing, now that an element is 272 bytes?
  - The class lists are already sent once each, by number; the tree gives every element a copy again, as sent and as read.
  - A trial branch keeps the batches of Tasks, Files, Messages and about 40 canvas entries, and replays them three ways by turns: as now, without class lists, and with each distinct list read and held once.
  - Two hosted jobs run it, one on each architecture (gh-51474238390, gh-51474262409).
- 2026-12-24T00:40Z x86_64, 748 elements of Tasks, 41 canvas entries (gh-51474262409): the gain is smaller than the count said, and another weight is larger.
  - Tasks: 3.8 MB held becomes 2.0; reading and applying its first batch, 3.3 ms becomes 2.3.
  - Canvas: 6.5 MB held becomes 4.9 after 41 entries; all batches, 111 ms becomes 88.
  - Files: 11.0 MB held becomes 10.9. Its 3,000 records alone are about 10 MB, 243 bytes each as sent and about 3.5 KB as held.
  - Next, once the arm64 job ends: what the records and the other sent props would weigh in a closer form.
- 2026-12-24T00:48Z Weighed piece by piece (gh-51475305515, arm64): the records of a list are the larger weight.
  - Files, 3,000 files: 10.1 MB of records held, 2.8 MB if objects of one shape share their names. That is 7.3 MB, and it grows with the folder.
  - Tasks: the sent props are 1.9 MB, of which class lists 1.1 MB. In the closer form, without class lists, 0.25 MB.
  - The page comes after the Quick Look round (T650), which the coordinator put first.
- 2026-12-24T00:59Z The page is kit/docs/proposals/kept-props.md at d962e4277 on kit/t1100-equal-lists. It recommends a list's records first (7.1 MB off Files at 3,000 files), then equal class lists (1.7 MB off Tasks, a quarter less time for a first batch).
- 2026-12-24T02:39Z The page is written and waits here: kit/docs/proposals/kept-props.md on kit/t1100-equal-lists. Its first change, a list's records, is under way as T1145 and comes first, as the coordinator agreed.
  - From T1145 already, for this one: a batch read straight into the kept form is faster than read as JSON and rewritten, and freeing a batch op by op while it is read may cost the drawing. The second is being measured.
- 2026-12-24T03:27Z started
- 2026-12-24T03:40Z Written: ba9829b17 of kit/t1100-landing, cut from the seventh joint tree with T1145 in it.
  - Elements with the same classes point to one list, as sent and as read. The reconciler and the wire do not change.
  - The table keeps a list as read only while an element has it. What cannot be read of a list is still named once for each kind of element.
  - An element has one pointer more; the core's test of its size allows 280 bytes for 272.
  - Unit tests of the core and of backend-rune: 640 pass on arm64, clippy clean (gh-51500870041). With a fault, a change of one element written into the shared list, two of the new tests fail, as they should.
  - Running on both architectures: before against after by turns, the canvas too (gh-51502320089 arm64, gh-51502345711 x86_64), and 30 parts of the behaviour checks (gh-51502370332 arm64, gh-51502405505 x86_64).
- 2026-12-24T04:21Z Measured by turns against the joint tree, ten rounds (gh-51502320089 arm64, gh-51502345711 x86_64).
  - Held at the end: Tasks 1.87 to 1.22 MB; the canvas after 41 entries 12.2 to 7.0 MB (arm64) and 7.6 to 4.5 MB (x86_64), two different samples; Files 3.19 to 3.07 MB.
  - A window of 3,000 plain elements: its first batch applied in 3.2 ms for 7.0 (arm64), 2.7 for 5.5 (x86_64); a change to all of them in 1.9 for 2.2, and 1.8 for 2.3; 8 MB less private memory.
  - Lists, their scroll and starts: the same, or a little faster.
  - A batch takes up to 0.15 ms longer to read, as class lists are read there now and no longer in the frame; read and applied together it is no slower.
  - Not settled: the private memory of Files is 0.2 to 1.5 MB more after than before, with two runs a side, though it holds less. Measured again with ten runs a side (gh-51508282392, gh-51508312908).
  - The canvas's private memory differs by 50 to 100 MB between runs of one module, so it says nothing here.
- 2026-12-24T04:27Z The behaviour checks: no failure in the parts that ran, 20 on arm64 (1,249 checks, gh-51502370332) and 19 on x86_64 (961, gh-51502405505).
  - Both jobs stopped at their limit of 45 minutes before the rest: too many parts in one job. The rest runs now (gh-51509130909, gh-51509147629).
  - Not judged for want of the compositor: material, lifetime.ours. They come with the full run.
- 2026-12-24T04:46Z checked: Commit and frame times by turns: none slower beyond its noise
- 2026-12-24T04:46Z checked: A change on one element never shows on another with the same classes: a check, seen to fail first
- 2026-12-24T04:46Z checked: The count before and after, for Tasks, Files and one canvas entry, and private memory measured on both architectures
- 2026-12-24T04:46Z The private memory is settled, ten runs a side, the old module measured twice (gh-51508282392 arm64, gh-51508312908 x86_64).
  - Files, just opened: 54.7 MB after, 55.1 and 55.4 before (arm64); 53.4 after, 53.6 and 53.4 before (x86_64). Not more, and not less that can be seen: the 1.5 MB of the first measure was noise.
  - Tasks: 102.1 for 102.9 MB (x86_64); 104.0 for 104.3 and 104.9 (arm64), within the noise.
  - So for these two apps the gain is small. It shows in windows of many elements: 8 MB less for 3,000.
  - The behaviour checks: all 30 parts have run on arm64, 1,335 checks and no failure (gh-51502370332, gh-51509130909). The last parts of x86_64 still run (gh-51509147629).
  - The documents are in: 3bb975dc4 of kit/t1100-landing.
- 2026-12-24T04:47Z The last parts pass on x86_64 (gh-51509147629): all 30 parts on both architectures, 1,335 checks each, no failure.
  - Not judged for want of the compositor: material, shape, see-through-start, lifetime.ours, patches.layer-only, active.ours.
  - Ready for the coordinator's reading: 3bb975dc4 of kit/t1100-landing. Conformance and the rest come with the tree's full run.
- 2026-12-24T04:52Z Read whole by the coordinator at 3bb975dc4 and accepted; it is in the next tree. The limit of 280 bytes an element stands.
  - The x86_64 job gh-51509147629 reads as failed on GitHub although every part in it passed: its script ends with a search that found no failed line, and that search's own answer became the job's.
  - The page's third change is not taken up: about 0.5 MB in Tasks by the count, and this one showed how little of that reaches an app's private memory.
- 2026-12-24T04:53Z blocked: finished; accepted, in the eighth joint tree, waits for its landing
- 2026-12-24T07:44Z done

## Result

On main in 73df3936f: elements with the same classes share one list; an element is 280 bytes; kit run 51534947132 and desktop run 51534951840, read job by job.
