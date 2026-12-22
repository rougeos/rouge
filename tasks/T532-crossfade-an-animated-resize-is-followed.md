---
id: T532
title: CrossFade: an animated resize is followed by the boxes around it
status: in-progress
owner: cross-fade agent
area: kit
created: 2026-12-22
updated: 2026-12-22T16:32Z
---

## Goal

The owner, 2026-12-22, in the overlays round (T194): "I think there's something glitchy with the core crossblurfade control, or with our layout: when the title changes, it's width changes instantly instead of animating."

Found by that round's agent: the cross-fade control animates its own box to the new content's size, but the boxes around it (a scroll fade, the item, a centering box) take the new size at once, so what the person sees is a jump. In the prototype it was fixed by asking for motion on each box around it.

An app's author will hit this with any cross-fade whose size changes inside a row or a centered box. The control, or the layout, should make the animated size the one its ancestors follow, without each of them asking.

To find out first: whether the control can report its animated size as its layout size (so ancestors follow for free), what that costs per frame, and what it changes for the entries that exist.

## Done when

- [ ] The cause stated from the code, with the smallest example (a cross-fade in a centered row whose text changes width)
- [ ] A fix in the library, or a documented rule with a check, shown to the owner in a design round on that example

## Log

- 2026-12-22T15:48Z From the frame recording of the overlays round (T194), 2026-12-22, four title changes of about 60 frames each:
  - the cross-fade's own box and the item around it do take the new width on the spring, over about 300 ms;
  - a sibling after it (the artist's text) lands at its final place on the first frame, then only drifts: its box has no spring of its own and does not follow its parent's, which the framework's motion rules say it should. This is the library's or the renderer's, not the prototype's;
  - a fade-truncating box wrapped around a cross-fade cuts both texts to its moving width with a hard edge: the box belongs inside each layer. That one is a rule for the docs.
  - To settle here: whether a box laid out after an animated one follows it without asking, and where the fault is if it does not.
- 2026-12-22T16:26Z assigned: cross-fade agent
- 2026-12-22T16:26Z Assigned to the cross-fade agent, whose reading of the code matches the overlays agent's recording: an element with no curve of its own borrows one only from its parent or its direct children, so one box in between is enough for the boxes around a resizing child to jump. The coordinator's ruling: the narrow rule (an element that sizes to its content follows the first curve in its subtree; one sized by its parent or the window never does), confirmed first with the frame recorder, with a list of which components' ancestors would newly animate, the pictures' count at rest and the cost of the extra pass measured on the large table.
- 2026-12-22T16:26Z started
- 2026-12-22T16:26Z Started on the coordinator's rulings (2026-12-22 16:26Z), branch kit/t532-follow-resize from main 3767d8cf.
  - First: reading, and the list of components with a curve of their own and whether an ancestor would newly animate under the rule; then the failing frame-recorder check; then Rust.
- 2026-12-22T16:28Z Point 2, the list, sent to the coordinator (from the code; nothing built):
  - A curve of its own: a spring prop, the layout prop, or any motion style (transition, duration-*, ease-*, spring-*; duration-250 with ease-out alone resolves as a spring). Motion runs only in animated batches.
  - Library: Switch (track 250 ms, thumb overshoot), AnimatedNumber (spring-settle), CrossFade (box spring-settle when animated; its layer always has a curve from duration-* ease-out). Nothing else in components/src.
  - Newly moving under the rule as written: content-sized groups around a switch (mild, visible); around an AnimatedNumber (intended); CrossFade's resize=instant would take its layer's curve and stop being instant (visible, wrong).
  - Prototypes: the now-playing item would follow the first curve in order (the level's bars tick several times a second).
  - Proposed refinements for the coordinator's ruling: (a) take only a descendant's layout curve (spring-*, the layout or spring prop), not a transition/duration/ease style; (b) nearest descendant first, ties by order.
- 2026-12-22T16:28Z The agent's reading of which components have a curve of their own (the switch, the animated number, the cross-fade; none in the segmented control, the disclosure, the sidebar or the table) showed two faults in 'the first curve in the subtree': a cross-fade set to resize at once would stop being instant, and the now-playing item would follow its level's bars. The coordinator's rulings: an ancestor takes only a descendant's layout curve, never a paint timing; and it follows the child whose own frame changed in that batch, not the first in order.
- 2026-12-22T16:31Z Coordinator's rulings, 2026-12-22 16:29Z:
  - (a) An ancestor takes only a descendant's layout curve (spring-*, the layout prop, a spring prop), never a transition/duration/ease timing; no stop class.
  - (b) It follows the child whose own frame changed in this batch, nearest first, then order; a child whose frame did not change gives nothing.
  - Finding on (b): the backend does not have the new frames where it chooses curves. It builds the element tree before the renderer lays out, and the renderer alone compares each element's old and new frame, inside its commit.
  - So (b) needs a commit on our renderer fork: a flag the backend sets on content-sized boxes, resolved bottom-up after layout. A rule on the nodes a batch touched is weaker and fails the now-playing level. Both are put to the coordinator.
  - The failing check (centered row; a box between the text and its row) is committed on the branch as 50c616c3, [skip ci]. It has not run: the remote machine cannot be reached.
- 2026-12-22T16:32Z The agent read that the backend does not have an element's old and new frames where the curve is chosen (layout runs later, inside the renderer), so 'the child whose frame changed' would need a patch on the renderer. The coordinator's ruling: no patch; a static rule instead: a layout curve goes up only through boxes that size to their content and stops at the first that does not (fixed size, or sized by its parent or the window); ties by nearest, then order. The renderer-side version stays the alternative if the static rule fails in one of the three real places.
