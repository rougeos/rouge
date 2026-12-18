// The selected task: its title, its status (a mark and a word), why it is blocked or that nobody
// has it yet (waiting for its area's coordinator, D78), its fields
// (owner, area, created, updated, and the task it is part of, a link that selects it), then its
// body drawn from the Markdown. A file that cannot be read shows its name, what is wrong and its
// text as it is. Opens scrolled to the top; a change to the same file keeps the place.
import { tiwi } from "@rouge-kit/style";
import { Icon } from "@rouge-kit/components";
import { circle, circleCheck, circleDot, circlePause, circleQuestionMark, triangleExclamationPoint, userRound } from "@rouge-kit/icons";
import { useLiveQuery } from "@rouge-kit/live-query";
import { useCallback, useMemo, type FC } from "react";
import { Choice } from "./choice.tsx";
import { splitChoice, type Answerer } from "./choice.ts";
import { dateSeconds } from "./parse.ts";
import { fullDate, fullTime, logTime } from "./format.ts";
import { Markdown } from "./markdown.tsx";
import { AREA_SQL, BY_ID_SQL, DETAIL_SQL, UNASSIGNED, type AreaRow, type DetailRow } from "./store.ts";
import { strings } from "./strings.ts";
import { markOf } from "./marks.ts";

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
}

//
// Style.
//

const Pane = tiwi.view`
  flex
  flex-col
  w-full
  px-6
  pt-5
  pb-8
  gap-4
`;

const Head = tiwi.view`
  flex
  flex-col
  w-full
  gap-1.5
`;

const Title = tiwi.text`
  w-full
  whitespace-normal
  text-lg
  font-semibold
  text-primary
`;

const StatusLine = tiwi.view`
  flex
  flex-row
  items-center
  gap-1.5

  ${{
    mark: {
      queued: "text-tertiary",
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

const Notice = tiwi.view`
  flex
  flex-row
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

const Fields = tiwi.view`
  flex
  flex-col
  w-full
  gap-1
`;

const Field = tiwi.view`
  flex
  flex-row
  items-start
  w-full
  gap-3
`;

const Label = tiwi.text`
  w-20
  shrink-0
  text-xs
  text-tertiary
`;

const Value = tiwi.text`
  grow
  w-0
  whitespace-normal
  text-xs
  text-primary
`;

const Link = tiwi.text`
  text-xs
  text-accent
  truncate
  min-w-0
  shrink
  focus-visible:ring-2
  ring-focus-ring
  rounded-sm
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
  const { folder, file, now, offset, testID, onSelect, onAnswer } = props;
  // Its own identity space for rows ("task-detail"), so the list's rows keep theirs (live-query
  // keeps a row's object by the first table named and its id).
  const t = useLiveQuery<DetailRow>(DETAIL_SQL, [folder, file], ["task-detail", "tasks"])[0];
  const parent = useLiveQuery<{ id: number; file: string; title: string }>(BY_ID_SQL, [folder, t?.parent ?? ""], ["task-parent", "tasks"])[0];
  // Its area from the folder's list (its name), if the list has it.
  const area = useLiveQuery<AreaRow>(AREA_SQL, [folder, t?.area ?? ""], ["task-area", "areas"])[0];
  // Log lines show their time in the reader's zone, as the rows do (the file keeps its UTC stamp).
  const time = useCallback((at: number) => logTime(at, now, offset), [now, offset]);
  // A choice for the owner is drawn as a form, not as Markdown (choice.tsx).
  const split = useMemo(() => splitChoice(t?.body ?? ""), [t?.body]);
  if (!t) return null;

  if (t.error != null) {
    return (
      <Pane role="none" testID={testID}>
        <Head role="none">
          <Title role="heading" testID={`${testID}-title`}>{t.file}</Title>
          <StatusLine role="none" $mark="broken"><Icon icon={MARKS.broken} size={14} /><StatusText>{strings.cannotRead}</StatusText></StatusLine>
        </Head>
        <Notice role="status" testID={`${testID}-problem`}>
          <NoticeIcon role="none" $danger><Icon icon={triangleExclamationPoint} size={14} /></NoticeIcon>
          <NoticeText>{t.error}</NoticeText>
        </Notice>
        <Section role="heading">{strings.contents}</Section>
        <Raw role="none"><RawText testID={`${testID}-raw`}>{t.raw ?? ""}</RawText></Raw>
      </Pane>
    );
  }

  const mark = markOf(t);
  // Besides the status: waiting on the owner, or blocked for another reason.
  const extra = t.waiting ? [strings.waitingOnYou] : t.blocked ? [strings.blocked] : [];
  const status = strings.status[t.status ?? "queued"];
  const created = t.created ? dateSeconds(t.created) : null;
  const areaName = area?.name ?? t.area ?? "";
  const isUnassigned = t.status !== "done" && (t.owner ?? "").trim().toLowerCase() === UNASSIGNED;
  return (
    <Pane role="none" testID={testID}>
      <Head role="none">
        <Title role="heading" testID={`${testID}-title`}>{t.title ?? ""}</Title>
        <StatusLine role="none" $mark={mark} testID={`${testID}-status`} aria-label={[status, ...extra].join(", ")}>
          <Icon icon={MARKS[mark]} size={14} />
          <StatusText>{[t.tid, status, ...extra].join(" · ")}</StatusText>
        </StatusLine>
      </Head>
      {t.blocked ? (
        <Notice role="status" testID={`${testID}-blocked`}>
          <NoticeIcon role="none"><Icon icon={circlePause} size={14} /></NoticeIcon>
          <NoticeText>{`${strings.blocked}: ${t.blocked}`}</NoticeText>
        </Notice>
      ) : null}
      {isUnassigned ? (
        <Notice role="status" testID={`${testID}-unassigned`}>
          <NoticeIcon role="none"><Icon icon={userRound} size={14} /></NoticeIcon>
          <NoticeText>{strings.unassignedNotice(areaName)}</NoticeText>
        </Notice>
      ) : null}
      {split.choice ? (
        <Choice choice={split.choice} tid={t.tid ?? ""} raw={t.body ?? ""} isDone={t.status === "done"} now={now} offset={offset}
          onAnswer={onAnswer} testID={`${testID}-choice`} />
      ) : null}
      <Fields role="none">
        <Field role="none"><Label>{strings.owner}</Label><Value testID={`${testID}-owner`}>{t.owner ?? ""}</Value></Field>
        <Field role="none"><Label>{strings.area}</Label><Value testID={`${testID}-area`}>{areaName}</Value></Field>
        <Field role="none"><Label>{strings.created}</Label><Value>{created != null ? fullDate(created) : ""}</Value></Field>
        <Field role="none"><Label>{strings.updated}</Label><Value testID={`${testID}-updated`}>{t.updated_at != null ? fullTime(t.updated_at, now, offset) : ""}</Value></Field>
        {t.parent ? (
          <Field role="none">
            <Label>{strings.parent}</Label>
            {parent ? (
              <Link role="link" aria-label={`${t.parent} ${parent.title}`} focusable testID={`${testID}-parent`} onPress={() => onSelect(parent.file)}>
                {`${t.parent} ${parent.title}`}
              </Link>
            ) : <Value testID={`${testID}-parent`}>{t.parent}</Value>}
          </Field>
        ) : null}
      </Fields>
      <Separator role="none" />
      <Markdown source={split.body} logTime={time} testID={`${testID}-body`} />
    </Pane>
  );
};
