// The Tasks app on the canvas: the window at a realistic size over the fixture folder, an empty
// folder beside a search with no matches, and a file that cannot be read. Each entry gets a fresh
// database filled from the fixture when it is opened.
import { entry, useNow } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import type { LiveDb } from "@rouge-kit/live-query";
import { FIXTURE_FILES } from "./fixture-files.ts";
import { loadFiles } from "./store.ts";
import { TasksWindow } from "./Tasks.tsx";
import { strings } from "./strings.ts";

const Note = tiwi.text`text-xs text-tertiary whitespace-normal`;
const GROUP = "Apps/Tasks";

/** The time the entries see: the fixture's times are set before it. */
export const NOW = "2026-12-16T18:00:00Z";
const FIXTURE = "fixture";
const EMPTY = "empty";
const fixture = (db: LiveDb) => {
  loadFiles(db, FIXTURE, FIXTURE_FILES);
  loadFiles(db, EMPTY, {});
};

const FAKE = "What is fake: the folder is the app's fixture (kit/apps/tasks/fixture/, sixteen made-up tasks, roles instead of names) loaded into the entry's database as the app loads a real folder; the time is fixed at 6:00 PM UTC; nothing watches a folder here (the app run with dev/open does).";

// The canvas has no folder to write to: Send Answer says so instead of writing.
const noWriting = () => Promise.reject(new Error(strings.canvasCannotAnswer));

function Window(props: Omit<Parameters<typeof TasksWindow>[0], "now">) {
  return <TasksWindow now={useNow()} onAnswer={noWriting} {...props} />;
}

export const Main = entry("Tasks", () => (
  <view className="flex flex-col gap-3">
    <Window folder={FIXTURE} />
    <Note className="w-[1000px]">{`Try: a row, or Up and Down in the list; the filter in the toolbar; the search, which matches titles, owners, ids and the text of each task; "Part of" in a task that belongs to another. The groups: files that cannot be read, tasks blocked on the owner, then in progress, queued and done, newest first. ${FAKE}`}</Note>
  </view>
), { group: GROUP, size: [1048, 760], padding: 24, background: "sunken", db: fixture, now: NOW });

export const Empty = entry("Tasks: empty folder, no matches", () => (
  <view className="flex flex-col gap-12">
    <Window folder={EMPTY} height={320} testID="tasks-empty" />
    <Window folder={FIXTURE} height={320} initialSearch="zebra" testID="tasks-nomatch" />
  </view>
), { group: GROUP, size: [1048, 736], padding: 24, background: "sunken", db: fixture, now: NOW });

export const Broken = entry("Tasks: a broken file", () => (
  <view className="flex flex-col gap-3">
    <Window folder={FIXTURE} start="T015-notes-from-the-review.md" height={520} testID="tasks-broken" />
    <Note className="w-[1000px]">{`A file whose fields cannot be read (here a status the board does not know) is shown first, under Needs Attention, with its name and what is wrong, never hidden. ${FAKE}`}</Note>
  </view>
), { group: GROUP, size: [1048, 620], padding: 24, background: "sunken", db: fixture, now: NOW });

export const Choosing = entry("Tasks: a choice for the owner", () => (
  <view className="flex flex-col gap-3">
    <Window folder={FIXTURE} start="T010-choose-the-default-text-size.md" height={480} testID="tasks-choice" />
    <Window folder={FIXTURE} start="T007-shell-the-dock.md" height={440} testID="tasks-answered" />
    <Note className="w-[1000px]">{`Above, a choice waiting on the owner: the options, the one the orchestrator leans to marked Recommended, a written answer, and Send Answer, which runs tools/task answer in the app (here it says the canvas does not write). Below, a choice answered: what was chosen, when, and Change Answer. ${FAKE}`}</Note>
  </view>
), { group: GROUP, size: [1048, 1100], padding: 24, background: "sunken", db: fixture, now: NOW });
