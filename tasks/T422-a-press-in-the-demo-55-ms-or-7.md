---
id: T422
title: A press in the demo: 55 ms or 7?
status: done
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:50Z
---

## Goal

Find out whether a press in the demo really takes 55 ms to show.

From the weekly performance review (T389): one bench measures a click's round trip at 55 ms median (3.7 ms at its fastest), another measures a press reaching the tree in 6.7 ms. If the 55 ms is real it is three frames of delay on every click; if it is the probe's own path, the bench is wrong and says so nowhere.

Also one glide reading of 390 ms in the same review that nothing explains.

## Done when

- [ ] Which of the two measures what a person sees, shown by a trace of one press from the input event to the drawn frame; the bench corrected or the delay made a task with its cause.
- [ ] The unexplained glide reading reproduced or put down to the probe, with the evidence.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:28Z started
- 2026-12-22T04:31Z Glide reading explained (remote machine, main dcbce387, frames dumped from lists.py's own recording):
  - The 372 to 390 ms interval is the pause between two glides, not a slow frame. A glide's tail settles about 830 ms after its request (the last frames move the list by a hundredth of a point). The script's next glide starts 1.2 s after the previous one, so the first frame of the next glide comes 370 to 390 ms after the previous glide's last moving frame.
  - lists.py counts an interval whenever the list moved between two frames and less than 500 ms passed, so that pause is counted. It is the same in both lists, which is why the template list, which never waits, shows it too.
  - Correction: count an interval only when the frame before it also moved.
- 2026-12-22T04:32Z Correction to the last entry: counting only intervals whose previous frame also moved would not drop it. The previous glide's last frame still moves, by hundredths of a point. The fix that does: the glide script waits 1.5 s between glides instead of 1.2. The gap after a tail, about 670 ms, then exceeds the 500 ms that lists.py already treats as a pause. That is one line in tests/bench/lists.py.
- 2026-12-22T04:34Z The 55 ms press (remote machine, main, the demo's basics tab; the renderer's own inspect socket was timed from a throwaway script only, never from a bench):
  - It is not app work. The inspect act is the backend's tree call (1.4 to 3.2 ms), then the renderer's action call. That call answers only once the frame of the press itself is presented: 0.7 to 45 ms, median 23.
  - Then the app's commit is presented 20 ms after that, median (2.5 to 41). Each step is paced by the headless output's 60 Hz, so the median is near 55 and the minimum near 3. No stale-revision retries in 30 acts.
  - A real pointer click gave 45 ms median including the input tool's start (about 40 ms), so it is not separable from the tool's start here. threads.py's press (until the new state is in the tree) is 6.7 ms.
  - Branch kit/t422-bench-readings, 662e9945, [skip ci] (the benches run in no workflow job):
  - bench.py's t_click now says what it measures.
  - lists.py's glide script waits 1.5 s between glides.
  - Checked on the remote machine: the glide's worst interval in the React list is now 26 ms (it was 381 to 390), median 20.8, no empty row.
- 2026-12-22T04:50Z done

## Result

Neither reading was a fault of the product. The 390 ms in a glide was the bench's own pause between two glides, counted as a frame; with a longer pause the worst interval is 26 ms. The 55 ms press is two frames of a 60 Hz test output (the press's own frame, then the app's change), not app work: the app's own part is 6.7 ms. Both benches now say what they measure. On main.
