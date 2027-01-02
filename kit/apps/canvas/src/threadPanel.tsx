// The panel at the right of the focused canvas: the task's design round, its thread and the
// owner's field, the same thread as in the task's details in the Tasks app, so the owner answers
// where they are looking. The newest entry is kept in view. It never takes the keyboard from the
// entry beside it: nothing in it is focused until the owner clicks the field.
import { memo, useLayoutEffect, useMemo, useRef } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Column } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { TASKS_KEYMAP } from "../../../../tools/tasks/src/commands.ts";
import { Thread } from "../../../../tools/tasks/src/thread.tsx";
import { latestIteration, splitThread, threadMoment, type Replier } from "../../../../tools/tasks/src/thread.ts";
import { ThreadComposer } from "../../../../tools/tasks/src/threadComposer.tsx";
import { useFocusTask } from "./useFocusTask.ts";

//
// Props.
//

interface ThreadPanelProps {
  /** The board's folder (tasks/ of the main checkout). */
  readonly folder: string;
  readonly tid: string;
  readonly now: Date;
  readonly offset: number;
  readonly testID: string;
  readonly onReply: Replier | undefined;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-[340px]
  shrink-0
  h-full
  bg-surface-1
`;

const Head = tiwi(Column)`
  w-full
  gap-0.5
  px-4
  pt-3
  pb-2.5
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

const Line = tiwi.view`
  w-full
  h-[0.5px]
  bg-line-1
`;

const Entries = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const EntriesContent = tiwi(Column)`
  w-full
  p-4
`;

const Empty = tiwi.text`
  w-full
  text-sm
  text-secondary
`;

const Foot = tiwi(Column)`
  w-full
  p-4
`;

//
// Component.
//

// Memoized: the focused canvas renders at each step of a zoom, and nothing of the thread changes then.
export const ThreadPanel = memo<ThreadPanelProps>(props => {
  const { folder, tid, now, offset, testID, onReply } = props;
  const { task } = useFocusTask(folder, tid);
  // The owner's field is the Tasks app's, whose Send is a command: it needs a registry around it.
  // Never active, so that it takes no key and publishes nothing beside the entry's own window.
  const commands = useCommandRegistry(TASKS_KEYMAP);
  const thread = useMemo(() => splitThread(task?.body ?? "").thread ?? [], [task?.body]);
  const moment = threadMoment(thread);
  const look = latestIteration(thread);
  const momentText = moment === "look" && look !== undefined ? t`Iteration ${look} is ready to look at` : moment === "working" ? t`The agent is working on it` : "";
  // The newest entry in view, in the frame that draws it.
  const scroll = useRef<HostNode>(null);
  useLayoutEffect(() => {
    if (scroll.current) {
      native.show(scroll.current, "end");
    }
  }, [thread.length]);

  return (
    <Layout role="region" aria-label={t`Design Round`} testID={testID}>
      <Head role="none">
        <Heading role="heading"><Tr>Design Round</Tr></Heading>
        <Moment role="status" testID={`${testID}-moment`}>{momentText}</Moment>
      </Head>
      <Line role="none" />
      <Entries ref={scroll} vertical initialScroll="end" testID={`${testID}-scroll`}>
        <EntriesContent role="none">
          {thread.length ? <Thread entries={thread} now={now} offset={offset} testID={`${testID}-thread`} /> : <Empty><Tr>No messages yet</Tr></Empty>}
        </EntriesContent>
      </Entries>
      <Line role="none" />
      {task && !task.isDone ? (
        <Foot role="none">
          <CommandWindow registry={commands} isActive={false}>
            <ThreadComposer tid={tid} raw={task.body} testID={`${testID}-composer`} onReply={onReply} />
          </CommandWindow>
        </Foot>
      ) : null}
    </Layout>
  );
});
