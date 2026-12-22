// A task's design round, in its details (specs/14-task-board.md, "Previews and the thread"): the
// button that opens what is being designed, the thread with the agent, and the owner's field. The
// same thread is the panel at the right of the focused canvas. Shown for a task with a preview or a
// thread; the field only while the task is not done.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import type { Previewer } from "./preview.ts";
import { PreviewButton } from "./previewButton.tsx";
import { t, Tr } from "@rouge-kit/intl";
import { Thread } from "./thread.tsx";
import { latestIteration, threadMoment, type Replier, type ThreadEntry } from "./thread.ts";
import { ThreadComposer } from "./threadComposer.tsx";

//
// Props.
//

interface DesignRoundProps {
  readonly tid: string;
  /** The task file's text: a change to it ends a send in progress. */
  readonly raw: string;
  /** The task's `preview` field, if any. */
  readonly preview: string | undefined;
  readonly thread: readonly ThreadEntry[];
  readonly isDone: boolean;
  readonly now: Date;
  readonly offset: number;
  readonly testID: string;
  readonly onPreview: Previewer | undefined;
  readonly onReply: Replier | undefined;
}

//
// Style.
//

const Box = tiwi(Column)`
  w-full
  gap-3
  px-4
  py-3
  rounded-md
  corner-continuous
  bg-fill-1
`;

const Heading = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

const Moment = tiwi.text`
  w-full
  whitespace-normal
  text-xs
  text-secondary
`;

//
// Component.
//

export const DesignRound: FC<DesignRoundProps> = props => {
  const { tid, raw, preview, thread, isDone, now, offset, testID, onPreview, onReply } = props;
  const moment = threadMoment(thread);
  const look = latestIteration(thread);
  const momentText = moment === "look" && look !== undefined ? t`Iteration ${look} is ready to look at` : moment === "working" ? t`The agent is working on it` : undefined;

  return (
    <Box role="group" aria-label={t`Design Round`} testID={testID}>
      <Heading role="heading"><Tr>Design Round</Tr></Heading>
      {preview !== undefined ? <PreviewButton tid={tid} preview={preview} now={now} testID={`${testID}-preview`} onPreview={onPreview} /> : null}
      {momentText !== undefined ? <Moment role="status" testID={`${testID}-moment`}>{momentText}</Moment> : null}
      {thread.length ? <Thread entries={thread} now={now} offset={offset} testID={`${testID}-thread`} /> : null}
      {!isDone ? <ThreadComposer tid={tid} raw={raw} testID={`${testID}-composer`} onReply={onReply} /> : null}
    </Box>
  );
};
