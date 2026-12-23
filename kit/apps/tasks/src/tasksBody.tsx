// The Tasks app's body, under its toolbar (tasksView.tsx, tasksWindow.tsx): the sidebar of lists,
// the task list and the selected task's details, each on a content card, and New Task.
import { useMemo, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { CommandScope } from "@rouge-kit/commands";
import { Column, Row, Sidebar } from "@rouge-kit/components";
import type { Answerer } from "./choice.ts";
import { Details } from "./details.tsx";
import type { Creator } from "./folder.ts";
import type { Previewer } from "./preview.ts";
import type { Replier } from "./thread.ts";
import { NewTaskDialog } from "./newTaskDialog.tsx";
import type { View } from "./store.ts";
import { t, Tr } from "@rouge-kit/intl";
import { TaskList } from "./taskList.tsx";
import { ReportDay } from "./reportDay.tsx";
import { ReportDays } from "./reportDays.tsx";
import type { TaskLinks } from "./markdown.tsx";
import { sectionsOf, type Panels, type SidebarTrial, type TasksState } from "./tasks-state.ts";

//
// Props.
//

interface TasksBodyProps {
  readonly s: TasksState;
  readonly folder: string;
  readonly now: Date;
  readonly offset: number;
  readonly panels: Panels;
  readonly sidebar: SidebarTrial;
  readonly testID: string;
  /** A content card, round the task list or the details (or both, in one panel). */
  readonly card: (children: ReactNode, testID: string) => ReactNode;
  readonly onAnswer?: Answerer;
  readonly onCreate?: Creator;
  readonly onReply?: Replier;
  readonly onPreview?: Previewer;
}

//
// Style.
//

// The task list's first row below the panels' top line: the list pane's pt-1 and the list's own
// 3 pt content inset (T150).
const FIRST_ROW = 7;
// The fade's length at rest at an end (--scroll-fade-min): a first row this far down is never
// faded at rest (the compare's `clear`).
const REST_FADE = 4;

const Body = tiwi(Row)`
  relative
  w-full
  grow
  min-h-0
`;

// The sidebar on the window's background, as the Files prototype's (no background or edge of its
// own). Its first row level with the first row inside the panels, not with the panels' top edge
// (owner, T150): 7 pt down, as the task list's first row is (the list pane's pt-1 and the list's
// own 3 pt content inset). The check tasks.sidebar-level-with-first-row holds the two together.
// With the scroll fade (T539) the list starts on the panels' top line, its fade beginning there,
// and the 7 points are the sidebar's own room above its first row (FIRST_ROW); without it (the
// compare), the pane's padding, as before.
const Lists = tiwi(Column)`
  w-[200px]
  shrink-0
  h-full

  ${{
    padded: "pt-[7px]",
  }}
`;

// The panels (owner, T150: "let's try to have the list and the details be two different panels
// instead of one segmented panel"): by default two cards, the task list's 300 pt wide and the
// details', with the window's 8 pt between them (the list card's end inset, as round the card);
// `panels="one"` keeps the single card with a line between the two, for the canvas's compare.
const ListColumn = tiwi(Column)`
  w-[308px]
  shrink-0
  h-full
`;

const Split = tiwi(Row)`
  w-full
  grow
  min-h-0
`;

const ListPane = tiwi(Column)`
  shrink-0
  h-full
  pt-1

  ${{
    panels: {
      one: `
        w-[300px]
        border-r
        border-line-0
      `,
      two: "w-full",
    },
  }}
`;

const Main = tiwi(Column)`
  grow
  h-full
`;

const Empty = tiwi(Column)`
  grow
  w-full
  items-center
  justify-center
  gap-1
  px-8
`;

const EmptyTitle = tiwi.text`
  text-sm
  font-semibold
  text-tertiary
`;

const EmptyText = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
  text-center
`;

// The details reach the card's rounded corners at its end: the scroll bar keeps clear of them
// (scroll-bar-inset-y-[4.5px], the card's 10 pt corner; windowContent.tsx).
const DetailsScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
  scroll-bar-inset-y-[4.5px]
`;

//
// Component.
//

export const TasksBody: FC<TasksBodyProps> = props => {
  const { s, folder, now, offset, panels, sidebar, testID, card, onAnswer, onCreate, onReply, onPreview } = props;
  const isEmpty = s.total === 0;
  const isReports = s.view === "reports";
  const sections = useMemo(() => sectionsOf(s), [s.waiting, s.areas]);
  // In a report, the id of a task the board has opens it.
  const taskLinks = useMemo<TaskLinks>(() => {
    const known = new Set(s.files.map((f) => f.tid));
    return { isKnown: (tid) => known.has(tid), onOpen: s.openTask };
  }, [s.files]);
  const listEmpty = isEmpty ? "" : s.search ? t`No Matches` : s.view === "inbox" ? t`Nothing Waiting on You` : t`No Tasks`;
  // The task list, then the details: in their own cards, or both in one card.
  const list = isReports ? (
    <ListPane role="none" $panels={panels}>
      <ReportDays days={s.days} areas={s.areas} selected={s.day} now={now} offset={offset} testID={`${testID}-days`} onSelect={s.setDay} />
    </ListPane>
  ) : (
    <ListPane role="none" $panels={panels}>
      <TaskList
        rows={s.rows}
        selected={s.shown}
        now={now}
        offset={offset}
        emptyText={listEmpty}
        isGrouped={s.view !== "inbox"}
        testID={`${testID}-list`}
        onSelect={s.select}
      />
    </ListPane>
  );
  const details = isReports ? (
    <Main role="none">
      {s.day == null ? (
        <Empty role="status" aria-label={t`No Reports Yet`} testID={`${testID}-no-reports`}>
          <EmptyTitle><Tr>No Reports Yet</Tr></EmptyTitle>
          <EmptyText><Tr>At the end of each day, each area’s coordinator writes a report of the day in the reports folder, beside the tasks. They show here as they are written.</Tr></EmptyText>
        </Empty>
      ) : (
        <DetailsScroll key={s.day} testID={`${testID}-report-scroll`}>
          <ReportDay folder={folder} day={s.day} areas={s.areas} area={s.reportArea} now={now} offset={offset} taskLinks={taskLinks}
            testID={`${testID}-report`} onPickArea={s.setReportArea} />
        </DetailsScroll>
      )}
    </Main>
  ) : (
    <Main role="none">
      {isEmpty ? (
        <Empty role="status" aria-label={t`No Tasks`} testID={`${testID}-empty`}>
          <EmptyTitle><Tr>No Tasks</Tr></EmptyTitle>
          <EmptyText><Tr>Task files in this folder show here as they are written.</Tr></EmptyText>
        </Empty>
      ) : s.shown == null ? (
        <Empty role="status" testID={`${testID}-none`}><EmptyTitle><Tr>No Task Selected</Tr></EmptyTitle></Empty>
      ) : (
        <DetailsScroll key={s.shown} testID={`${testID}-details-scroll`}>
          <Details folder={folder} file={s.shown} now={now} offset={offset} testID={`${testID}-details`} onSelect={s.select} onAnswer={onAnswer} onReply={onReply} onPreview={onPreview} />
        </DetailsScroll>
      )}
    </Main>
  );
  return (
    <Body role="none">
      <Lists role="none" $padded={sidebar === "today"}>
        <Sidebar label={t`Lists`} sections={sections} selected={s.view} onSelect={(id) => s.setView(id as View)} scrollFade={sidebar !== "today"}
          topInset={sidebar === "aligned" ? FIRST_ROW : sidebar === "clear" ? REST_FADE : 0} testID={`${testID}-sidebar`} />
      </Lists>
      {panels === "two" ? (
        <>
          <ListColumn role="none">{card(list, `${testID}-list-panel`)}</ListColumn>
          {card(details, `${testID}-content`)}
        </>
      ) : card(<Split role="none">{list}{details}</Split>, `${testID}-content`)}
      {s.isNewOpen ? (
        // Modal for commands too: Command-Return in the dialog never sends the answer behind it.
        <CommandScope name="new-task" isModal>
          <NewTaskDialog areas={s.areas} area={s.view.startsWith("area:") ? s.view.slice("area:".length) : null} files={s.files}
            testID={`${testID}-new-task`} onCreate={onCreate} onDone={s.openNew} onCancel={() => s.setNewOpen(false)} />
        </CommandScope>
      ) : null}
    </Body>
  );
};

