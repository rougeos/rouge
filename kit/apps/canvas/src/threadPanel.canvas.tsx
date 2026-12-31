// The focused canvas's thread panel (threadPanel.tsx) over made-up tasks: a round with two
// iterations, a round not yet started, and the owner's message being sent. Its controller,
// useFocusTask, reads a task file; here a fake returns the task.
import { entry, useNow } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { useThreadReply } from "../../../../tools/tasks/src/useThreadReply.ts";
import { ThreadPanel } from "./threadPanel.tsx";
import { useFocusTask } from "./useFocusTask.ts";

//
// Constants.
//

const NOW = "2026-12-16T18:00:00Z";

const BODY = `## Goal

The lock screen's gold.

## Thread

- 2026-12-16T16:40Z agent, iteration 1: the gold is warmer, and the clock a step lighter
  - look at the top edge in dark
  - waiting for: your eyes on the gold
- 2026-12-16T16:52Z owner: warmer is right, but it reads muddy at 1x. A bit less saturated?
- 2026-12-16T16:52Z agent, state: seen
- 2026-12-16T16:55Z agent, state: needs a rebuild, about two minutes
- 2026-12-16T17:01Z agent, iteration 2: saturation 8% lower; the clock as before
  - compare with iteration 1 in light, at 100% and 200%
  - waiting for: yes, or what to change
`;

const task = (body: string): readonly Fake[] => [
  fake(useFocusTask, () => ({ task: { tid: "T123", title: "Lock screen: the gold", body, isDone: false } })),
];
const SENDING: readonly Fake[] = [
  ...task(BODY),
  fake(useThreadReply, () => ({ canSend: true, isSending: true, error: undefined, send: () => Promise.resolve(false) })),
];
const noReplying = () => Promise.reject(new Error("The canvas does not write files."));

//
// Style.
//

const Panels = tiwi(Row)`
  gap-6
  h-[640px]
`;

const Box = tiwi.view`
  h-full
  rounded-md
  corner-continuous
  border
  border-line-1
  overflow-hidden
`;

//
// Entries.
//

export const Panel = entry("Focused canvas: the thread panel", () => {
  const now = useNow();
  return (
    <Panels>
      <Box><Fakes fakes={task(BODY)}><ThreadPanel folder="" tid="T123" now={now} offset={0} testID="panel-round" onReply={noReplying} /></Fakes></Box>
      <Box><Fakes fakes={task("## Goal\n\ng\n")}><ThreadPanel folder="" tid="T123" now={now} offset={0} testID="panel-empty" onReply={noReplying} /></Fakes></Box>
      <Box><Fakes fakes={SENDING}><ThreadPanel folder="" tid="T123" now={now} offset={0} testID="panel-sending" onReply={noReplying} /></Fakes></Box>
    </Panels>
  );
}, { group: "Prototypes/Design round", size: [1120, 700], now: NOW });
