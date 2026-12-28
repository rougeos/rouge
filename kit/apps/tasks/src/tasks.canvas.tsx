// The Tasks app on the canvas: the window at a realistic size over the fixture folder (opened on
// the inbox, and on All Tasks), an empty folder beside a search with no matches, a file that
// cannot be read, and a choice for the owner. Each entry gets a fresh database filled from the
// fixture when it is opened. The last entries replace some of the app's controllers with fakes
// (kit/docs/app-structure.md), for states the fixture cannot reach: a folder with areas and no
// task, a very long question, an answer being sent, a writer that fails.
import { entry, useNow } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Preview, SegmentedControl, Column, Row } from "@rouge-kit/components";
import { fake, Fakes, realOf, type Fake } from "@rouge-kit/react";
import { useState, type FC, type ReactNode } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { TASKS_KEYMAP } from "./commands.ts";
import type { LiveDb } from "@rouge-kit/live-query";
import { FIXTURE_FILES } from "./fixture-files.ts";
import { loadFiles, type AreaRow } from "./store.ts";
import type { Panels } from "./tasks-state.ts";
import { TasksWindow, type TasksWindowProps } from "./tasksWindow.tsx";
import { t } from "@rouge-kit/intl";
import { useNewTask } from "./useNewTask.ts";
import { useTaskAnswer, type TaskAnswerController } from "./useTaskAnswer.ts";
import { useTaskDetails } from "./useTaskDetails.ts";
import { useTaskFolder } from "./useTaskFolder.ts";
import { useTaskList } from "./useTaskList.ts";
import { DesignRound } from "./designRound.tsx";
import { splitThread } from "./thread.ts";
import { useTaskPreview, type TaskPreviewController } from "./useTaskPreview.ts";
import { useThreadReply } from "./useThreadReply.ts";
import { parsePreview, type PreviewStatus } from "./preview.ts";

//
// Constants.
//

const GROUP = "Prototypes/Tasks";

/** The time the entries see: the fixture's times are set before it. */
export const NOW = "2026-12-16T18:00:00Z";
const FIXTURE = "fixture";
const EMPTY = "empty";
const fixture = (db: LiveDb) => {
  loadFiles(db, FIXTURE, FIXTURE_FILES);
  loadFiles(db, EMPTY, {});
};

const FAKE = "What is fake: the folder is the app's fixture (kit/apps/tasks/fixture/, sixteen made-up tasks and a list of four areas, roles instead of names) loaded into the entry's database as the app loads a real folder; the time is fixed at 6:00 PM UTC; nothing watches a folder here (the app run with dev/open does).";

// The canvas has no folder to write to: Send Answer says so instead of writing.
const noWriting = () => Promise.reject(new Error(t.string`The canvas does not write files: open the app with dev/open to answer.`));
const noCreating = () => Promise.reject(new Error(t.string`The canvas does not write files: open the app with dev/open to create a task.`));
const noReplying = () => Promise.reject(new Error(t.string`The canvas does not write files: open the app with dev/open-mac to write.`));

// The fixture with two of its tasks on the critical path: one in progress, and the newest question
// waiting on the owner, which the Inbox would otherwise list last.
const PRIORITY = ["T004-scroll-bar-that-stays-inside-the-edge.md", "T010-choose-the-default-text-size.md"];
const priorityFixture = (db: LiveDb) => {
  loadFiles(db, FIXTURE, {
    ...FIXTURE_FILES,
    ...Object.fromEntries(PRIORITY.map((file) => [file, FIXTURE_FILES[file]!.replace("\n---\n", "\npriority: high\n---\n")])),
  });
};

const SIZE = { group: GROUP, padding: 24, background: "sunken", db: fixture, now: NOW } as const;

const PANELS: { value: Panels; label: string }[] = [{ value: "two", label: "Two panels" }, { value: "one", label: "One panel" }];

const FAKED = "What is fake: the controllers named here return made-up values in place of reading the fixture or running the writer; every component is the app's own, with its own state.";

// A folder with its list of areas and no task yet.
const AREAS: readonly AreaRow[] = [
  { id: 1, aid: "os", name: "OS", coordinator: "os coordinator", open: 0 },
  { id: 2, aid: "kit", name: "Kit", coordinator: "kit coordinator", open: 0 },
  { id: 3, aid: "apps", name: "Apps", coordinator: "kit coordinator", open: 0 },
];
const NO_TASKS: readonly Fake[] = [
  fake(useTaskFolder, () => ({ waiting: 0, total: 0, areas: AREAS, files: [] })),
  fake(useTaskList, () => ({ rows: [] })),
];

// T010's question, as long as an agent may write one: the real task, with this body.
const LONG_BODY = `## Goal

Body text at 13 or 14 pt.

## Choice

Which size is body text in every app, in the sidebar's rows, in the details, in the text of a dialog and in the menus, given that the canvas shows both sizes side by side in "Text: default size (compare)", that 13 pt is what the components were drawn at until now and what every picture in the checks holds, and that 14 pt is closer to what current macOS uses in its own apps, but would make the toolbar and the sidebar taller by a point each and change the pictures of every component?

Whichever is chosen becomes the token every text reads; the other is removed from the canvas.

1. 13 pt, as the canvas has it today, with the pictures as they are
2. 14 pt, closer to current macOS, with every picture drawn again
3. 13 pt in the sidebar and the menus, 14 pt in the details and in dialogs, which means two body sizes in the design tokens instead of one

Lean: 1
`;
const LONG_QUESTION: readonly Fake[] = [
  fake(useTaskDetails, (folder, file) => {
    const details = realOf(useTaskDetails)(folder, file);
    return details.task?.tid === "T010" ? { ...details, task: { ...details.task, body: LONG_BODY } } : details;
  }),
];

// Sending an answer, frozen in one state: in flight, or refused by the writer with its reason.
const answering = (state: Pick<TaskAnswerController, "isSending" | "error">): readonly Fake[] => [
  fake(useTaskAnswer, () => ({ canSend: true, isSending: state.isSending, error: state.error, send: () => {}, clearError: () => {} })),
];
const SENDING = answering({ isSending: true, error: undefined });
const ANSWER_FAILED = answering({ isSending: false, error: "T010 changed on disk since the window read it: read it again, then send" });

// A design round (specs/14-task-board.md, "Previews and the thread"): the fixture's T016 with a
// preview and a thread of made-up messages, two iterations, the second waiting for the owner.
const ROUND_PREVIEW = "canvas kit/t123-lock-screen: Lock screen; Lock screen: wrong password";
const ROUND_BODY = `## Goal

The lock screen's gold, settled with the owner in the preview.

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

## Log

- 2026-12-16T16:30Z started
`;
const ROUND: readonly Fake[] = [
  fake(useTaskDetails, (folder, file) => {
    const details = realOf(useTaskDetails)(folder, file);
    return details.task?.tid === "T016" ? { ...details, task: { ...details.task, preview: ROUND_PREVIEW, waiting: 1, body: ROUND_BODY } } : details;
  }),
  fake(useTaskList, (folder, view, filter, search) => {
    const list = realOf(useTaskList)(folder, view, filter, search);
    return { rows: list.rows.map((r) => (r.tid === "T016" ? { ...r, look: 2, waiting: 1 } : r)) };
  }),
];

// The preview's button in each state it can be in: a fake for useTaskPreview each.
const previewing = (preview: string, status: PreviewStatus, extra: Partial<TaskPreviewController> = {}): readonly Fake[] => [
  fake(useTaskPreview, () => ({ target: parsePreview(preview), status, canOpen: status.state !== "missing", isOpening: false, error: undefined, open: () => {}, ...extra })),
];
const NOW_S = Date.parse(NOW) / 1000;
const PAGE_PREVIEW = "page App icons: the first set";
const PREVIEW_STATES: readonly { label: string; preview: string; fakes: readonly Fake[] }[] = [
  { label: "A canvas entry, closed", preview: ROUND_PREVIEW, fakes: previewing(ROUND_PREVIEW, { state: "closed" }) },
  { label: "Its native module being built", preview: ROUND_PREVIEW, fakes: previewing(ROUND_PREVIEW, { state: "building", since: NOW_S - 40, estimate: 150 }) },
  { label: "Open", preview: ROUND_PREVIEW, fakes: previewing(ROUND_PREVIEW, { state: "open" }) },
  { label: "Failed", preview: ROUND_PREVIEW, fakes: previewing(ROUND_PREVIEW, { state: "failed", reason: "no worktree on this machine has kit/t123-lock-screen checked out" }) },
  { label: "A website from a branch, closed", preview: "web branding/t1645-home: /", fakes: previewing("web branding/t1645-home: /", { state: "closed" }) },
  { label: "A page", preview: PAGE_PREVIEW, fakes: previewing(PAGE_PREVIEW, { state: "ready", host: "claude.ai" }) },
  { label: "A page of a project on this machine", preview: PAGE_PREVIEW, fakes: previewing(PAGE_PREVIEW, { state: "ready", host: undefined }) },
  { label: "A page whose address is not here", preview: PAGE_PREVIEW, fakes: previewing(PAGE_PREVIEW, { state: "missing" }) },
];
const ROUND_THREAD = splitThread(ROUND_BODY).thread ?? [];
// The owner's message on its way, and refused.
const REPLY_SENDING: readonly Fake[] = [
  fake(useThreadReply, () => ({ canSend: true, isSending: true, error: undefined, send: () => Promise.resolve(false) })),
];
const REPLY_FAILED: readonly Fake[] = [
  fake(useThreadReply, () => ({ canSend: true, isSending: false, error: "T016 is done", send: () => Promise.resolve(false) })),
];

// New Task after the writer refused the task.
const CREATE_FAILED: readonly Fake[] = [
  fake(useNewTask, () => ({ canCreate: true, isBusy: false, arrived: undefined, error: "cannot write the new task's file: permission denied", create: () => {} })),
];

//
// Props.
//

interface WindowProps extends Pick<TasksWindowProps, "folder" | "initialView" | "start" | "initialSearch" | "panels" | "isNewTaskInitiallyOpen" | "height" | "testID"> {
  /** The app's controllers to replace, for an entry that shows a state the fixture cannot. */
  readonly fakes?: readonly Fake[];
}

//
// Style.
//

const Note = tiwi.text`
  w-[1100px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const States = tiwi(Row)`
  flex-wrap
  gap-6
  w-[1144px]
`;

const State = tiwi(Column)`
  gap-2
  w-[560px]
`;

const StateLabel = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

const Stacked = tiwi.view`
  flex
  flex-col
  gap-12
`;

const SwitchRow = tiwi.view`
  flex
  flex-row
`;

//
// Component.
//

/** The commands around one state's design round, whose field's Send is one: a registry each, so that
 *  two fields filled in are not two handlers of one command, and never active. */
const OwnCommands: FC<{ readonly children: ReactNode }> = props => {
  const { children } = props;
  const registry = useCommandRegistry(TASKS_KEYMAP);
  return <CommandWindow registry={registry} isActive={false}>{children}</CommandWindow>;
};

/** The app's window on the canvas, which has no folder to write to. */
const Window: FC<WindowProps> = props => {
  const { folder, initialView, start, initialSearch, panels, isNewTaskInitiallyOpen, height, testID, fakes = [] } = props;
  return (
    <Fakes fakes={fakes}>
      <TasksWindow folder={folder} now={useNow()} initialView={initialView} start={start} initialSearch={initialSearch} panels={panels}
        isNewTaskInitiallyOpen={isNewTaskInitiallyOpen} height={height} testID={testID} onAnswer={noWriting} onCreate={noCreating} onReply={noReplying} />
    </Fakes>
  );
};

//
// Entries.
//

export const Main = entry("Tasks", () => (
  <Page>
    <Window folder={FIXTURE} />
    <Note>{`It opens on the Inbox, since three tasks wait on the owner: the tasks waiting on the owner across areas, oldest question first. Try: the sidebar (All Tasks, or an area, with its open tasks counted); a row, or Up and Down in the list; the filter in the toolbar; the search, which matches titles, owners, ids and the text of each task. ${FAKE}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 760] });

// The owner asked to try the task list and the details as two panels (T150); the single card
// with a line between them, as it was, stays here to compare.
export const PanelsCompare = entry("Tasks: one panel or two (compare)", () => {
  const [panels, setPanels] = useState<Panels>("two");
  return (
    <Page>
      <SwitchRow>
        <SegmentedControl options={PANELS} value={panels} onChange={setPanels} label="Panels" size="small" testID="tasks-panels-switch" />
      </SwitchRow>
      <Window folder={FIXTURE} initialView="all" panels={panels} testID="tasks-panels" />
      <Note>{`Two panels (the app's layout): the task list and the details each on their own card, 8 pt apart, as the card is 8 pt from the window's edges. One panel: both on one card with a line between them, as before. ${FAKE}`}</Note>
    </Page>
  );
}, { ...SIZE, size: [1148, 800] });

export const All = entry("Tasks: all tasks", () => (
  <Page>
    <Window folder={FIXTURE} initialView="all" testID="tasks-all" />
    <Note>{`All Tasks: files that cannot be read first, then in progress, queued and done, newest first (done: most recently finished). A task waiting on the owner stays in its status group with a question mark; a task blocked for another reason has the pause mark. "Part of" in a task that belongs to another selects it. ${FAKE}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 760] });

export const Priority = entry("Tasks: priority tasks", () => (
  <Page>
    <Window folder={FIXTURE} initialView="all" start="T004-scroll-bar-that-stays-inside-the-edge.md" height={640} testID="tasks-priority" />
    <Window folder={FIXTURE} initialView="inbox" start="T010-choose-the-default-text-size.md" height={440} testID="tasks-priority-inbox" />
    <Note>{`Two tasks the lead coordinator marked as priority (tools/task priority): each stands first in its group, above, and in the Inbox, below, with a flag before its title and in its details. ${FAKE}`}</Note>
  </Page>
), { ...SIZE, db: priorityFixture, size: [1148, 1200] });

export const Empty = entry("Tasks: empty folder, no matches", () => (
  <Stacked>
    <Window folder={EMPTY} height={320} testID="tasks-empty" />
    <Window folder={FIXTURE} height={320} initialView="all" initialSearch="zebra" testID="tasks-nomatch" />
  </Stacked>
), { ...SIZE, size: [1148, 736] });

export const Broken = entry("Tasks: a broken file", () => (
  <Page>
    <Window folder={FIXTURE} initialView="all" start="T015-notes-from-the-review.md" height={520} testID="tasks-broken" />
    <Note>{`A file whose fields cannot be read (here a status the board does not know) is shown first in All Tasks, under Needs Attention, with its name and what is wrong, never hidden. ${FAKE}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 620] });

export const Unassigned = entry("Tasks: a new task, unassigned", () => (
  <Page>
    <Window folder={FIXTURE} initialView="area:kit" start="T013-sound-settings-panel.md" height={440} testID="tasks-unassigned" />
    <Note>{`A task nobody has been given yet (owner "unassigned", as New Task writes it): the details say it waits for its area's coordinator, named from the folder's list of areas; the coordinator's watch prints it, and assigning it removes the notice. ${FAKE}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 560] });

export const Creating = entry("Tasks: new task", () => (
  <Page>
    {/* In a preview the dialog draws in place, over the window's body, not as a modal surface. */}
    <Preview><Window folder={FIXTURE} initialView="area:kit" isNewTaskInitiallyOpen height={560} testID="tasks-creating" /></Preview>
    <Note>{`New Task, from the toolbar: a title, the area (preset to the area shown) and, if wanted, a goal. Create runs tools/task new with the owner "unassigned" in the app (here it says the canvas does not write); its controls stay disabled until the new file is in, then it closes with the task selected. ${FAKE}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 680] });

export const Asking = entry("Tasks: an open question for the owner", () => (
  <Page>
    <Window folder={FIXTURE} initialView="inbox" start="T012-boot-test-on-the-lab-machine.md" height={480} testID="tasks-question" />
    <Note>{`A question with no options, in the Inbox: the owner writes a reply and presses Send Reply, which runs tools/task answer in the app (here it says the canvas does not write). ${FAKE}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 600] });

export const Choosing = entry("Tasks: a choice for the owner", () => (
  <Page>
    <Window folder={FIXTURE} initialView="inbox" start="T010-choose-the-default-text-size.md" height={480} testID="tasks-choice" />
    <Window folder={FIXTURE} initialView="area:kit" start="T007-shell-the-dock.md" height={440} testID="tasks-answered" />
    <Note>{`Above, a choice waiting on the owner, in the Inbox: the options, the one the agent leans to marked Recommended, a written answer, and Send Answer, which runs tools/task answer in the app (here it says the canvas does not write). Below, a choice answered, in the Kit area: what was chosen, when, and Change Answer. ${FAKE}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 1100] });

export const NoTasks = entry("Tasks: areas and no task yet", () => (
  <Page>
    <Window folder={FIXTURE} fakes={NO_TASKS} height={360} testID="tasks-no-tasks" />
    <Note>{`A folder with its list of areas and no task in it: the sidebar lists the areas with nothing open, the list and the details say there are no tasks, and New Task can be used. Faked: useTaskFolder and useTaskList. ${FAKED}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 480] });

export const LongQuestion = entry("Tasks: a very long question", () => (
  <Page>
    <Window folder={FIXTURE} initialView="inbox" start="T010-choose-the-default-text-size.md" fakes={LONG_QUESTION} height={640} testID="tasks-long-question" />
    <Note>{`A question of several long lines and three options, one of them long: the question wraps, its paragraphs keep their break, and the options wrap beside their buttons. Faked: useTaskDetails, which returns the fixture's T010 with a longer body. ${FAKED}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 760] });

export const Sending = entry("Tasks: an answer being sent", () => (
  <Page>
    <Window folder={FIXTURE} initialView="inbox" start="T010-choose-the-default-text-size.md" fakes={SENDING} height={480} testID="tasks-sending" />
    <Note>{`From the press of Send Answer until the task file holds the answer: the options, the written answer and Send Answer are disabled, and nothing is drawn ahead of the file. The option picked before the press is the form's own state and is not set here. Faked: useTaskAnswer, sending. ${FAKED}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 600] });

export const AnswerFailed = entry("Tasks: an answer that failed", () => (
  <Page>
    <Window folder={FIXTURE} initialView="inbox" start="T010-choose-the-default-text-size.md" fakes={ANSWER_FAILED} height={520} testID="tasks-answer-failed" />
    <Note>{`The writer refused the answer: its one-line reason under the form, the form enabled again to send once more. Faked: useTaskAnswer, with a made-up reason. ${FAKED}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 640] });

export const CreateFailed = entry("Tasks: new task, failed", () => (
  <Page>
    {/* In a preview the dialog draws in place, over the window's body, not as a modal surface. */}
    <Preview><Window folder={FIXTURE} initialView="area:kit" isNewTaskInitiallyOpen fakes={CREATE_FAILED} height={560} testID="tasks-create-failed" /></Preview>
    <Note>{`New Task after the writer refused the task: its one-line reason under the fields, which stay enabled to try again. Faked: useNewTask, with a made-up reason. ${FAKED}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 680] });

export const Round = entry("Tasks: a design round", () => (
  <Page>
    <Window folder={FIXTURE} initialView="all" start="T016-task-board-app.md" fakes={ROUND} height={720} testID="tasks-round" />
    <Note>{`A task in a design round: in its details, Open Preview (the focused canvas of the entries it names, from the agent's branch), where the round stands, the thread with the agent (the latest iteration marked) and the owner's field, which sends on Command-Return or Send through tools/task thread owner in the app (here it says the canvas does not write). In the list, the row says the iteration waiting for the owner's eyes. Faked: useTaskDetails (the fixture's T016 with a preview and a thread) and useTaskList (its row with the iteration). ${FAKED}`}</Note>
  </Page>
), { ...SIZE, size: [1148, 860] });

export const RoundStates = entry("Tasks: a design round's button and field", () => {
  const now = useNow();
  return (
    <States>
      {PREVIEW_STATES.map((st) => (
        <State key={st.label}>
          <StateLabel>{st.label}</StateLabel>
          <Fakes fakes={st.fakes}>
            <OwnCommands>
              <DesignRound tid="T016" raw="" preview={st.preview} thread={[]} isDone={false} now={now} offset={0} testID={`round-${st.label}`}
                onPreview={undefined} onReply={noReplying} />
            </OwnCommands>
          </Fakes>
        </State>
      ))}
      <State>
        <StateLabel>The owner's message being sent</StateLabel>
        <Fakes fakes={REPLY_SENDING}>
          <OwnCommands>
            <DesignRound tid="T016" raw="" preview={undefined} thread={ROUND_THREAD.slice(0, 2)} isDone={false} now={now} offset={0} testID="round-sending"
              onPreview={undefined} onReply={noReplying} />
          </OwnCommands>
        </Fakes>
      </State>
      <State>
        <StateLabel>The owner's message refused</StateLabel>
        <Fakes fakes={REPLY_FAILED}>
          <OwnCommands>
            <DesignRound tid="T016" raw="" preview={undefined} thread={[]} isDone={false} now={now} offset={0} testID="round-failed"
              onPreview={undefined} onReply={noReplying} />
          </OwnCommands>
        </Fakes>
      </State>
    </States>
  );
}, { ...SIZE, size: [1192, 1100] });
