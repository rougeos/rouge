// The selected task: its title, its status (a mark and a word), why it is blocked or that nobody
// has it yet (waiting for its area's coordinator, D78), its fields
// (owner, area, created, updated, and the task it is part of, a link that selects it), then its
// body drawn from the Markdown. A file that cannot be read shows its name, what is wrong and its
// text as it is. Opens scrolled to the top; a change to the same file keeps the place. What it
// shows of the folder comes from its controller, useTaskDetails (kit/docs/app-structure.md).
import { tiwi } from "@rouge-kit/style";
import { Column, Icon, Link, Row } from "@rouge-kit/components";
import { circle, circleCheck, circleDot, circlePause, circleQuestionMark, flag, triangleExclamationPoint, userRound } from "@rouge-kit/icons";
import { useCallback, useMemo, type FC } from "react";
import { Choice } from "./choice.tsx";
import { splitChoice, type Answerer } from "./choice.ts";
import { DesignRound } from "./designRound.tsx";
import type { Previewer } from "./preview.ts";
import { splitThread, type Replier } from "./thread.ts";
import { dateSeconds } from "./parse.ts";
import { fullDate, fullTime, logTime } from "./format.ts";
import { Markdown } from "./markdown.tsx";
import { UNASSIGNED } from "./store.ts";
import { t, Tr } from "@rouge-kit/intl";
import { markOf, statusName } from "./marks.ts";
import { useTaskDetails } from "./useTaskDetails.ts";

//
// Constants.
//

const MARKS = { queued: circle, "in-progress": circleDot, done: circleCheck, blocked: circlePause, waiting: circleQuestionMark, broken: triangleExclamationPoint } as const;

//
// Props.
//

interface DetailsProps {
  readonly folder: string;
  readonly file: string;
  readonly now: Date;
  readonly offset: number;
  readonly testID: string;
  readonly onSelect: (file: string) => void;
  readonly onAnswer?: Answerer;
  readonly onReply?: Replier;
  readonly onPreview?: Previewer;
}

//
// Style.
//

const Pane = tiwi(Column)`
  select-text
  w-full
  px-6
  pt-5
  pb-8
  gap-4
`;

const Head = tiwi(Column)`
  w-full
  gap-1.5
`;

const Title = tiwi.text`
  select-text
  w-full
  whitespace-normal
  text-lg
  font-semibold
  text-primary
`;

const StatusLine = tiwi(Row)`
  items-center
  gap-1.5

  ${{
    mark: {
      queued: "text-secondary",
      "in-progress": "text-accent",
      done: "text-positive",
      blocked: "text-warning",
      waiting: "text-warning",
      broken: "text-danger",
    },
  }}
`;

const StatusText = tiwi.text`
  text-xs
  text-secondary
`;

// The task's id and status: the one of the line's texts a person copies from.
const Identity = tiwi(StatusText)`
  select-text
`;

// After the status: a priority task's flag and the word, quiet whatever the status's color.
const Priority = tiwi(Row)`
  items-center
  gap-1
  ms-1.5
  text-secondary
`;

const Notice = tiwi(Row)`
  items-start
  w-full
  gap-2
  px-3
  py-2
  rounded-md
  corner-continuous
  bg-notice-fill
  border
  border-notice-line
`;

const NoticeText = tiwi.text`
  select-text
  grow
  w-0
  whitespace-normal
  text-xs
  text-primary
`;

const NoticeIcon = tiwi.view`
  shrink-0
  pt-0.5
  text-warning

  ${{
    danger: "text-danger",
  }}
`;

const Fields = tiwi(Column)`
  w-full
  gap-1
`;

const Field = tiwi(Row)`
  items-start
  w-full
  gap-3
`;

const Label = tiwi.text`
  w-20
  shrink-0
  text-xs
  text-secondary
`;

const Value = tiwi.text`
  select-text
  grow
  w-0
  whitespace-normal
  text-xs
  text-primary
`;

const Separator = tiwi.view`
  w-full
  h-px
  bg-line-0
`;

const Section = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

const Raw = tiwi.view`
  w-full
  px-3
  py-2
  rounded-md
  corner-continuous
  bg-fill-1
`;

const RawText = tiwi.text`
  select-text
  w-full
  whitespace-normal
  font-mono
  text-code-xs
  text-primary
`;

//
// Component.
//

export const Details: FC<DetailsProps> = props => {
  const { folder, file, now, offset, testID, onSelect, onAnswer, onReply, onPreview } = props;
  const { task, parent, area } = useTaskDetails(folder, file);
  // Log lines show their time in the reader's zone, as the rows do (the file keeps its UTC stamp).
  const time = useCallback((at: number) => logTime(at, now, offset), [now, offset]);
  // A choice for the owner is drawn as a form, and a design round's thread as a thread, not as
  // Markdown (choice.tsx, designRound.tsx).
  const split = useMemo(() => {
    const c = splitChoice(task?.body ?? "");
    const th = splitThread(c.body);
    return { choice: c.choice, thread: th.thread, body: th.body };
  }, [task?.body]);
  if (!task) return null;

  if (task.error != null) {
    return (
      <Pane role="none" testID={testID}>
        <Head role="none">
          <Title role="heading" testID={`${testID}-title`}>{task.file}</Title>
          <StatusLine role="none" $mark="broken"><Icon icon={MARKS.broken} size={14} /><StatusText><Tr>This file cannot be read</Tr></StatusText></StatusLine>
        </Head>
        <Notice role="status" testID={`${testID}-problem`}>
          <NoticeIcon role="none" $danger><Icon icon={triangleExclamationPoint} size={14} /></NoticeIcon>
          <NoticeText>{task.error}</NoticeText>
        </Notice>
        <Section role="heading"><Tr>Contents</Tr></Section>
        <Raw role="none"><RawText testID={`${testID}-raw`}>{task.raw ?? ""}</RawText></Raw>
      </Pane>
    );
  }

  const mark = markOf(task);
  // Besides the status: waiting on the owner, or blocked for another reason.
  const extra = task.waiting ? [t`Waiting on You`] : task.blocked ? [t`Blocked`] : [];
  const status = statusName(task.status);
  const rank = task.priority ? [t`Priority`] : [];
  const created = task.created ? dateSeconds(task.created) : null;
  const areaName = area?.name ?? task.area ?? "";
  const isUnassigned = task.status !== "done" && (task.owner ?? "").trim().toLowerCase() === UNASSIGNED;
  return (
    <Pane role="none" testID={testID}>
      <Head role="none">
        <Title role="heading" testID={`${testID}-title`}>{task.title ?? ""}</Title>
        <StatusLine role="none" $mark={mark} testID={`${testID}-status`} aria-label={[status, ...extra, ...rank].join(", ")}>
          <Icon icon={MARKS[mark]} size={14} />
          <Identity testID={`${testID}-id`}>{[task.tid, status, ...extra].join(" · ")}</Identity>
          {task.priority ? (
            <Priority role="none" testID={`${testID}-priority`}><Icon icon={flag} size={12} /><StatusText><Tr>Priority</Tr></StatusText></Priority>
          ) : null}
        </StatusLine>
      </Head>
      {task.blocked ? (
        <Notice role="status" testID={`${testID}-blocked`}>
          <NoticeIcon role="none"><Icon icon={circlePause} size={14} /></NoticeIcon>
          <NoticeText testID={`${testID}-blocked-text`}><Tr>Blocked: {task.blocked}</Tr></NoticeText>
        </Notice>
      ) : null}
      {isUnassigned ? (
        <Notice role="status" testID={`${testID}-unassigned`}>
          <NoticeIcon role="none"><Icon icon={userRound} size={14} /></NoticeIcon>
          <NoticeText><Tr>Unassigned: waiting for the {areaName} coordinator</Tr></NoticeText>
        </Notice>
      ) : null}
      {split.choice ? (
        <Choice choice={split.choice} tid={task.tid ?? ""} raw={task.body ?? ""} isDone={task.status === "done"} now={now} offset={offset}
          onAnswer={onAnswer} testID={`${testID}-choice`} />
      ) : null}
      {task.preview != null || split.thread !== undefined ? (
        <DesignRound tid={task.tid ?? ""} raw={task.body ?? ""} preview={task.preview ?? undefined} thread={split.thread ?? []} isDone={task.status === "done"}
          now={now} offset={offset} testID={`${testID}-round`} onPreview={onPreview} onReply={onReply} />
      ) : null}
      <Fields role="none">
        <Field role="none"><Label><Tr>Owner</Tr></Label><Value testID={`${testID}-owner`}>{task.owner ?? ""}</Value></Field>
        <Field role="none"><Label><Tr>Area</Tr></Label><Value testID={`${testID}-area`}>{areaName}</Value></Field>
        <Field role="none"><Label><Tr>Created</Tr></Label><Value>{created != null ? fullDate(created) : ""}</Value></Field>
        <Field role="none"><Label><Tr>Updated</Tr></Label><Value testID={`${testID}-updated`}>{task.updated_at != null ? fullTime(task.updated_at, now, offset) : ""}</Value></Field>
        {task.parent ? (
          <Field role="none">
            <Label><Tr>Part of</Tr></Label>
            {parent ? (
              <Value><Link testID={`${testID}-parent`} onPress={() => onSelect(parent.file)}>{`${task.parent} ${parent.title}`}</Link></Value>
            ) : <Value testID={`${testID}-parent`}>{task.parent}</Value>}
          </Field>
        ) : null}
      </Fields>
      <Separator role="none" />
      <Markdown source={split.body} logTime={time} testID={`${testID}-body`} />
    </Pane>
  );
};
