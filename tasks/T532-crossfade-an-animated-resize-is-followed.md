---
id: T532
title: CrossFade: an animated resize is followed by the boxes around it
status: done
owner: cross-fade agent
area: kit
created: 2026-12-22
updated: 2026-12-22T18:16Z
---

## Goal

The owner, 2026-12-22, in the overlays round (T194): "I think there's something glitchy with the core crossblurfade control, or with our layout: when the title changes, it's width changes instantly instead of animating."

Found by that round's agent: the cross-fade control animates its own box to the new content's size, but the boxes around it (a scroll fade, the item, a centering box) take the new size at once, so what the person sees is a jump. In the prototype it was fixed by asking for motion on each box around it.

An app's author will hit this with any cross-fade whose size changes inside a row or a centered box. The control, or the layout, should make the animated size the one its ancestors follow, without each of them asking.

To find out first: whether the control can report its animated size as its layout size (so ancestors follow for free), what that costs per frame, and what it changes for the entries that exist.

## Done when

- [x] The cause stated from the code, with the smallest example (a cross-fade in a centered row whose text changes width)
- [x] A fix in the library, or a documented rule with a check, shown to the owner in a design round on that example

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
- 2026-12-22T16:36Z Coordinator's rule (b'), 16:32Z: a layout curve goes up only through content-sized boxes and stops at the first that is not one. Ties: the nearest in the tree, then order. No renderer patch.
  - Checks from the code, sent to the coordinator:
  - Content-sized on an axis: own size unset, auto or fit (min and max allowed). On the parent's main axis: no grow; shrink counts. On the cross axis: fit, or not stretched, or stretched in a parent that is itself content-sized. Absolute elements, aspect ratios, virtual lists and roots: never.
  - The now-playing level's box is fixed in height but content-sized in width. So the rule also needs an element's own curve to go up only on axes where that element is content-sized. Its bars, fixed on both, then carry nothing. Proposed.
  - Switch: the track is fixed and its curve is a transition. Nothing goes up.
  - Newly moving: around AnimatedNumber and an animated CrossFade (intended); NowPlayingMover while it moves (transforms only, rare); the demo's toasts column (an improvement).
  - Failing check started on the remote machine: run 20261222-163311-e629.
- 2026-12-22T16:37Z The coordinator stopped the inferred rule after three rounds of refinement, before anything was built: stated statically it needed a per-axis definition of 'sized to its content', a clause for stretched children, a limit on where a curve may start and a two-way pass, and still moved things nobody asked to move; decided after layout it is one sentence but a patch on the renderer. Decided instead: the core's rule stays (an element with no curve takes its parent's or a direct child's); what surrounds an animated resize follows when its author gives it the same spring, documented with the smallest example in both components' READMEs and the motion doc; the library fixes only what is its own (the component's outermost element must be the one that carries the curve). Following decided after layout is written down as not done, with what it would take, for the next renderer move (T385).
- 2026-12-22T16:40Z New plan from the coordinator, 16:37Z: the core's rule stays; the boxes around an animated resize get the same spring from their author, documented; the library fixes only its own outermost element; the check in two halves; three real places annotated; a 'not done, and why' in the motion doc for T385.
- 2026-12-22T16:43Z The check, in two halves (2e70bdd5, [skip ci]):
  - The smallest example: a row of 'by', the text, 'now', centered in a 320 pt box. And a plain box between the text and its row, as the scroll fade around the now-playing title.
  - With the row (or the box between) given the text's spring-settle: the row and both words must move on the text's curve. In every frame their share of the way is within 0.1 of the text box's growth.
  - Without it, the same numbers are printed as today's jump and not judged.
  - The queued run on the first version (20261222-163311-e629) was stopped before it started. Replaced by 20261222-164254-1280, one batched job.
  - Point 3, from the code: CrossFade's and AnimatedNumber's outermost element is the one that carries spring-settle (CrossFade only with resize animated). So a caller's row gets the curve by the direct-child rule, and nothing is to fix inside them.
- 2026-12-22T16:43Z The three real places, from the code:
  - Now-playing title (overlays branch): its local fix is the documented form, spring-settle on the fixed box that centers the item (and on the title's frame, and a box around the level).
  - A button whose label changes: not possible today. Button's label is a text element, and a view inside a text is not drawn. Put to the coordinator as a possible library task.
  - A table header: a title is text only, and the cell is fixed width with a growing gap, so nothing around it would move. Nothing to annotate.
- 2026-12-22T16:44Z From the code: both components already carry their curve on their outermost element, so nothing is to fix inside them. A button whose label changes through a cross-fade is not possible today (a view cannot sit inside a button's text label): written down in the README as a limit, no task until an app asks. A table header's title is a text in a fixed-width cell: nothing to do. The check's frames are being recorded on the remote machine.
- 2026-12-22T16:44Z Coordinator, 16:44Z:
  - A button with a changing label is not a task yet: no app has asked. It goes in CrossFade's README as something it cannot do today (a view cannot sit inside a button's text label), so the first app that needs it finds the answer.
  - The table header: nothing to do. A column's title is text only, and the header cell has a fixed width with a growing gap that takes up any change of the title's width.
  - If the sibling numbers show a row's children landing and then drifting, that is a fault with its own task, brought to the coordinator before the doc.
- 2026-12-22T16:52Z Waiting on the remote machine since 16:43Z: run 20261222-164254-1280 is queued for a slot (two kit jobs at once). Started by the older remote tool, so it waits outside the new line; per the coordinator, it is not resubmitted.
  - Main merged into the branch (8b1d52b8, [skip ci]) for the new remote tool.
- 2026-12-22T17:01Z On the coordinator's word, 17:01Z: the old job was stopped and the same job submitted once with the new tool, ahead of the line: run 20261222-170146-e9f8, on 8b1d52b8.
- 2026-12-22T17:11Z Run 20261222-170146-e9f8 on 8b1d52b8 passed: all 33 cross-fade checks, the new follow checks included.
  - With spring-settle on the row or on the box between, the row and both words track the text box's growth exactly, frame by frame (largest gap 0.00, 14 to 15 frames between the rests).
  - Today, without it: the row and the word before jump the whole way in the first frame. The box between jumps too. The word after a centered text first jumps back by its whole way, then slides.
  - A sibling in the text's own row (the T318 case) tracks exactly. So a row's children do not land and then drift: no renderer fault.
  - On the overlays branch, the fade box has a transition of its own while the item moves, which stops the flow from the centering box. That is one reason a box inside may still need its own spring.
  - Docs, 7da76e4b ([skip ci]):
  - The protocol's Motion section: following a size that animates, the example both ways, the measurements, and 'not done, and why' for T385.
  - CrossFade's and AnimatedNumber's README rows, with the button-label limit in CrossFade's row.
  - A changes.md note.
  - No component code changed, so the pictures at rest cannot change: nothing they draw is touched.
- 2026-12-22T17:11Z checked: The cause stated from the code, with the smallest example (a cross-fade in a centered row whose text changes width)
- 2026-12-22T17:12Z checked: A fix in the library, or a documented rule with a check, shown to the owner in a design round on that example
- 2026-12-22T17:12Z Landed on main as 1ed0d02c: the documented rule (what surrounds an animated size follows when given the same spring), the example both ways with its measurements, and the checks (33 of 33 cross-fade checks on the remote machine, run 170146-e9f8; with the spring the row and both words are within 0.00 of the text box's growth in every frame; without it they jump in the first frame). No component code changed. No design round: nothing a person sees changes; the coordinator tells the owner. Stays open until main's next run has seen it.
- 2026-12-22T17:12Z Landed by the coordinator as 1ed0d02c: docs and checks, no component code. No design round, since nothing a person sees changes; the coordinator takes the second Done-when item.
  - The agent removed its read-only copy of the pinned renderer source (448 MB, in its worktree's build folder).
- 2026-12-22T18:16Z done

## Result

An animated resize of a CrossFade is followed by the boxes around it, on the same spring, so a title that changes no longer makes its neighbors jump.

Landed as 1ed0d02c. Main's run 51129720537 on bacd3199, read by the coordinator: every job green on both architectures; 717 picture lines, 252 conformance lines and the four behaviour shards pass with nothing failing; the only unjudged lines are the parts that run under our compositor on x86_64, which never gets one there (kit/docs/ci.md).

Left for T547: a cross-fade in a row too narrow for its text.
