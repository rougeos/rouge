---
id: T1146
title: Canvas pictures: a large image is in the first off-screen shot
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-24
updated: 2026-12-24T01:25Z
---

## Goal

An off-screen picture of a canvas entry (`kit-canvas snapshot`) shows a large image, or waits until it can.

Today the first shot of a large image can come out blank on macOS, while the tool says that the entry is settled. It looks like a fault of the design, and it cost two agents time on 2026-12-24 (T1118, T1120).

What is known:
- An entry with one image of 1440 by 960 points, at 2x (decoded at 2880 by 1920), was blank in its first shot in 2 of 3 plain entries with main's native module. The second shot, in the other appearance, had it.
- With an image of 400 by 240 or 640 by 880 points it was never seen.
- A colored box or text in the same place is always drawn.
- Which entry misses varies from run to run. In one variation both shots were blank.
- Seen twice on its own: in the entries of T1118, and by Apps in those of T1120, where drawing the entry again alone brought the image back.
- Hosted Linux, which draws on the processor, had the image each time. On macOS it was seen on the graphics processor and on the processor.

What is supposed, and not shown: `idle` waits until no image is loading, which is when it is decoded, and the shot is taken before the frame that draws it.

The small example:

```tsx
const Big = tiwi.view`w-[1440px] h-[960px] shrink-0`;
const Box = tiwi.view`w-[728px] h-[486px] overflow-hidden`;
export const Large = entry("A large image", () => <Box><Big><Picture source={svg1440x960} label="Hills" /></Big></Box>, { size: "content" });
```

Drawn with `kit-canvas snapshot FOLDER --scale 2`, several times.

## Done when

- [ ] The cause is shown, with the example above, on macOS.
- [ ] The example has its image in both appearances, in 20 runs of 20 on macOS, at 1x and 2x.
- [ ] A shot that still lacks an image says so, instead of being told as settled.
- [ ] Pictures take no more than a tenth longer than before, measured on the framework's entries.

## Log

- 2026-12-24T01:13Z Two points of the goal, more exactly:
  - The 2 blank entries of 3 were one run with main's module: one image of 1440 by 960 points, and one of 1000 by 667. The third entry, also 1440 by 960, had its image in that run.
  - The processor's case was seen with an image inside the zoom view of T1118 and the renderer asked to start on the processor; that it did was not checked.
- 2026-12-24T01:14Z started: Reading how the picture tool decides that an entry is settled, while T1118 waits for the owner.
- 2026-12-24T01:15Z Read, nothing run yet. What is known from the sources:
  - `idle` waits until no picture is being decoded, then for the renderer's own idle.
  - A large picture gets a texture of its own. We ask the renderer to drop the decoded pixels once they are on the graphics processor; if that texture is not there when a frame is drawn, the picture is left out of the frame and decoded again on another thread.
  - The renderer's idle counts neither that second decode nor an upload that is under way.
  - So a shot can be taken in between, and be told as settled. The second shot has the picture, because the decode has ended by then.
  - Not shown yet: that this is what happens in the blank shots, and why the texture would be missing in the first frame. The sources read are the fork's checkout, which was not compared with the commit the framework pins.
  - If it is so, a window has the same gap for a moment: a large picture would be told as loaded before it is drawn. To be measured with the same trial.
  - Next: a trial on macOS that takes several shots of one entry after `idle`, at 0, 50, 200 and 1000 ms, with the image trace on. It compiles nothing. Asking the coordinator where it may run.
- 2026-12-24T01:25Z The coordinator allows one off-screen run on the owner's Mac, with the module that is there, two minutes at most, once the load is under 15. A script waits for that; the load was 85 when it began to wait.
  - The coordinator's word on the repair: if the supposed cause is right, a window has the gap too and "loaded" is said too early; then that is what is repaired, not the tool's waiting.
  - The trial: four large pictures and a small one to compare with, at 2x, in both appearances. After `idle`, shots one after the other for 1.2 s, with the image trace on the same clock.
  - How it will be read: a picture that appears about one decode's time after it was told as shown points to a second decode; one that appears a frame or two later points to an upload or to the order of the frames. If no shot is blank, the run shows nothing.
