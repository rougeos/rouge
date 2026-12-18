// The Tasks app on the canvas: the window at a realistic size over the fixture folder (opened on
// the inbox, and on All Tasks), an empty folder beside a search with no matches, a file that
// cannot be read, and a choice for the owner. Each entry gets a fresh database filled from the
// fixture when it is opened.
import { entry, useNow } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Preview, SegmentedControl } from "@rouge-kit/components";
import { useState, type FC } from "react";
import type { LiveDb } from "@rouge-kit/live-query";
import { FIXTURE_FILES } from "./fixture-files.ts";
import { loadFiles } from "./store.ts";
import type { Panels } from "./tasks-state.ts";
import { TasksWindow, type TasksWindowProps } from "./tasksWindow.tsx";
import { strings } from "./strings.ts";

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
const noWriting = () => Promise.reject(new Error(strings.canvasCannotAnswer));
const noCreating = () => Promise.reject(new Error(strings.canvasCannotCreate));

const SIZE = { group: GROUP, padding: 24, background: "sunken", db: fixture, now: NOW } as const;

const PANELS: { value: Panels; label: string }[] = [{ value: "two", label: "Two panels" }, { value: "one", label: "One panel" }];

//
// Props.
//

type WindowProps = Pick<TasksWindowProps, "folder" | "initialView" | "start" | "initialSearch" | "panels" | "isNewTaskInitiallyOpen" | "height" | "testID">;

//
// Style.
//

const Note = tiwi.text`
  w-[1100px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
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

/** The app's window on the canvas, which has no folder to write to. */
const Window: FC<WindowProps> = props => {
  const { folder, initialView, start, initialSearch, panels, isNewTaskInitiallyOpen, height, testID } = props;
  return (
    <TasksWindow folder={folder} now={useNow()} initialView={initialView} start={start} initialSearch={initialSearch} panels={panels}
      isNewTaskInitiallyOpen={isNewTaskInitiallyOpen} height={height} testID={testID} onAnswer={noWriting} onCreate={noCreating} />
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
