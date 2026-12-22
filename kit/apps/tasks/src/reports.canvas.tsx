// The Tasks app's Reports section on the canvas (T447): the window over the app's fixture of
// tasks, with the coordinators' reports faked (kit/docs/app-structure.md): five made-up days of
// four areas, one day with an area missing, a long report, a report whose fields are wrong, and no
// report at all. The reports are written as files are and read by the app's own parser
// (report.ts); only the two controllers that read them from the database are replaced.
import { entry, useNow } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { useState, type FC } from "react";
import type { LiveDb } from "@rouge-kit/live-query";
import { t } from "@rouge-kit/intl";
import { FIXTURE_FILES } from "./fixture-files.ts";
import { parseReport, reportPlace } from "./report.ts";
import type { ReportsLayout } from "./reportDay.tsx";
import { loadFiles, type ReportRow } from "./store.ts";
import { TasksWindow } from "./tasksWindow.tsx";
import { useReport } from "./useReport.ts";
import { useReports } from "./useReports.ts";

//
// Constants.
//

const GROUP = "Prototypes/Tasks";
const NOW = "2026-12-16T18:00:00Z";
const FIXTURE = "fixture";
const SIZE = { group: GROUP, padding: 24, background: "sunken", db: (db: LiveDb) => loadFiles(db, FIXTURE, FIXTURE_FILES), now: NOW } as const;

const noWriting = () => Promise.reject(new Error(t.string`The canvas does not write files: open the app with dev/open to answer.`));

const LAYOUTS: { value: ReportsLayout; label: string }[] = [
  { value: "stacked", label: "One after the other" },
  { value: "picker", label: "One area at a time" },
];

const FAKED = "What is fake: the tasks are the app's fixture (sixteen made-up tasks, four areas, roles instead of names); the reports are made up for this page, written as report files are and read by the app's own parser, and given to the window by fakes of useReports and useReport; the time is fixed at 6:00 PM UTC.";

// Made-up reports, as files of the reports folder (reports/README.md). The ids of tasks are the
// fixture's, so their links open a task; D012 is a decision, shown as text.
const REPORT_FILES: Readonly<Record<string, string>> = {
  "2026-12-16/os.md": `---
date: 2026-12-16
area: os
coordinator: os coordinator
---

# OS, 2026-12-16

## In short

The fonts are fetched at build time again, from the second mirror.

The boot test on the lab machine waits for your answer on the second disk (T012).

## Landed on main

- Fonts from a pinned mirror, checked against their hashes (T005). Built on both architectures; not yet booted on the lab machine.

## Waiting on the owner

- May the boot test wipe the second disk too? (T012)
`,
  "2026-12-16/kit.md": `---
date: 2026-12-16
area: kit
coordinator: kit coordinator
---

# Kit, 2026-12-16

## In short

The desktop shell now moves and resizes windows, and the dock has its place at the bottom edge.

The one thing that needs you: the default text size (T010).

## Landed on main

- Windows that move by their title bar and resize from a corner, in the shell prototype (T006). Seen on the build machine at scale 1 and 2.
- The snapshot runner draws every entry in light and dark (T014).

## In progress

- The clock and the status area, by the status agent (T008): the clock is done, the network and sound marks are next.
- The task board app, by the task board agent (T016).

## Next

- The dock (T007), now that its place is decided.
`,
  "2026-12-16/apps.md": `---
date: 2026-12-16
area: apps
coordinator: apps coordinator
---

# Apps, 2026-12-16

## In short

A quiet day: the sound settings panel is queued for the next agent (T013).

## Next

- Give T013 to an agent once the shell's status area lands.
`,
  "2026-12-16/design.md": `---
date: 2026-12-16
area: design
coordinator: design coordinator
---

# Design, 2026-12-16

## In short

Two questions are with you: the accent color (T009) and the default text size (T010).

## Waiting on the owner

- The accent color: three are side by side in the canvas, "Accent: compare" (T009).
- The default text size: 13 or 14 pt (T010).
`,
  "2026-12-15/os.md": `---
date: 2026-12-15
area: os
coordinator: os coordinator
---

# OS, 2026-12-15

## In short

The font mirror stopped answering at noon; the build waits on it (T005).

## Problems and bottlenecks

- Three builds failed on the font download, 40 minutes each. A second mirror would lift it.
`,
  "2026-12-15/kit.md": `---
date: 2026-12-15
area: kit
coordinator: kit coordinator
---

# Kit, 2026-12-15

## In short

The scroll bar keeps inside the scroller's edge, as measured on macOS (T004).

## Landed on main

- The bar drawn with the measured insets: 2 pt from the edge, 3 pt at the ends (T004).

## In progress

- A check on drawn frames that fails on the old bar (T004).
`,
  "2026-12-15/apps.md": `---
date: 2026-12-15
area: apps
coordinator: apps coordinator
---

# Apps, 2026-12-15

## In short

Nothing landed; the sound settings panel was written up as a task (T013).
`,
  "2026-12-14/os.md": `---
date: 2026-12-14
area: os
coordinator: os coordinator
---

# OS, 2026-12-14

## In short

The boot test is written and needs your word before it wipes a disk (T012).
`,
  "2026-12-14/kit.md": `---
date: 2026-12-14
area: kit
coordinator: kit coordinator
---

# Kit, 2026-12-14

## In short

A long day for the shell prototype: the menu bar, the focus and the pictures (T006).

The window frame is drawn by the framework everywhere now (T001).

The one thing that needs you: nothing today.

## Landed on main

- The window frame drawn by the framework, with an entry for each of its states (T001). Checked in light and dark, at scale 1 and 2.
- The menu bar at its measured height, 24 pt, empty for now (T006).
- The app menu from the window that has the focus (T006).
- The focus follows the frontmost window (T006).
- The text sizes come from the token ladder, none of our own (T003).
  - Every component was drawn again; 212 pictures changed by a point or less.
  - The pictures were read by the coordinator, not only compared.

## In progress

- The shell prototype, by the shell agent (T006): moving and resizing windows are next.
- The scroll bar insets, by the scrolling agent (T004): measuring on macOS in the test VM.
- The icon set from a pinned version (T002): the generator runs; the package is not yet published to the apps.

## Decided

- Windows stack in the order they were opened; a press brings one forward. This is the coordinator's choice, put to you in the next report if you would rather decide it.
- The design tokens are the only source of text sizes (D012).

## Problems and bottlenecks

- The pictures job took 31 minutes against its usual 12, because every component was drawn again at both scales.
  - Measured on the run of the token change; the next runs are back to 12 minutes.
  - Drawing only what changed would lift it: proposed as a task for next week.
- The build machine was busy for an hour with another area's suite; the shell's checks waited.

To see what the pictures job spent its time on:

\`\`\`
kit/tests/tools/ci status --steps pictures
\`\`\`

## Next

1. The scroll bar's check on drawn frames (T004).
2. Moving and resizing windows in the shell (T006).
3. The dock, once its place is decided (T007).
4. The clock and the status area (T008).
`,
  "2026-12-14/apps.md": `---
date: 2026-12-14
area: apps
coordinator: apps coordinator
---

# Apps, 2026-12-14

## In short

No app work today: waiting for the shell's status area.
`,
  "2026-12-14/design.md": `---
date: 2026-12-14
area: design
coordinator: design coordinator
---

# Design, 2026-12-14

## In short

Three accents are on the canvas for you to compare (T009).
`,
  "2026-12-13/os.md": `---
date: 2026-12-13
area: os
coordinator: os coordinator
---

# OS, 2026-12-13

## In short

The font task started: the fonts are to be fetched once and checked against pinned hashes (T005).
`,
  "2026-12-13/kit.md": `---
date: 2026-12-13
area: kit
coordinator: kit coordinator
---

# Kit, 2026-12-13

## In short

The keyboard work was written up (T011); the shell's menus are next.
`,
  // Written late and copied from the day before: its date is wrong.
  "2026-12-13/apps.md": `---
date: 2026-12-12
area: apps
coordinator: apps coordinator
---

# Apps, 2026-12-13

## In short

Read the task board's first version and wrote down what the apps will need from it (T016).
`,
  // No block of fields at all.
  "2026-12-13/design.md": `# Design, 2026-12-13

## In short

The accent's three candidates were drawn (T009).
`,
  "2026-12-12/os.md": `---
date: 2026-12-12
area: os
coordinator: os coordinator
---

# OS, 2026-12-12

## In short

The lab machine reaches its rescue system from the network again.
`,
  "2026-12-12/kit.md": `---
date: 2026-12-12
area: kit
coordinator: kit coordinator
---

# Kit, 2026-12-12

## In short

The shell prototype started (T006), and its first two pieces were written up (T007, T008).
`,
};

// The rows the app's database would hold for those files.
const REPORT_ROWS: readonly ReportRow[] = Object.entries(REPORT_FILES).flatMap(([file, text], i) => {
  const place = reportPlace(file);
  if (!place) return [];
  const r = parseReport(place.day, place.area, text);
  return [{ id: i + 1, file, day: r.day, area: r.area, coordinator: r.coordinator, body: r.body, problem: r.problem }];
});
const DAYS = [...new Set(REPORT_ROWS.map((r) => r.day))].sort().reverse()
  .map((day) => ({ id: REPORT_ROWS.find((r) => r.day === day)!.id, day, areas: REPORT_ROWS.filter((r) => r.day === day).map((r) => r.area) }));

// The reports folder with those files, and with none.
const REPORTS: readonly Fake[] = [
  fake(useReports, () => ({ days: DAYS })),
  fake(useReport, (_folder, day) => ({ reports: REPORT_ROWS.filter((r) => r.day === day) })),
];
const NO_REPORTS: readonly Fake[] = [
  fake(useReports, () => ({ days: [] })),
  fake(useReport, () => ({ reports: [] })),
];

//
// Props.
//

interface ReportsPageProps {
  /** The day selected first. */
  readonly day: string | undefined;
  readonly height: number;
  readonly note: string;
  readonly testID: string;
  readonly fakes: readonly Fake[];
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const SwitchRow = tiwi.view`
  flex
  flex-row
`;

const Note = tiwi.text`
  w-[1100px]
  text-xs
  text-tertiary
  whitespace-normal
`;

//
// Component.
//

/** The window on Reports, with the two layouts of a day to switch between. */
const ReportsPage: FC<ReportsPageProps> = props => {
  const { day, height, note, testID, fakes } = props;
  const [layout, setLayout] = useState<ReportsLayout>("stacked");
  return (
    <Page>
      <SwitchRow>
        <SegmentedControl label="Layout" value={layout} options={LAYOUTS} size="small" testID={`${testID}-layout`} onChange={setLayout} />
      </SwitchRow>
      <Fakes fakes={fakes}>
        <TasksWindow folder={FIXTURE} now={useNow()} initialView="reports" initialDay={day} reportsLayout={layout} height={height} testID={testID}
          onAnswer={noWriting} />
      </Fakes>
      <Note>{`${note} ${FAKED}`}</Note>
    </Page>
  );
};

//
// Entries.
//

export const Reports = entry("Tasks: reports", () => (
  <ReportsPage day={undefined} height={720} testID="tasks-reports" fakes={REPORTS}
    note="Reports, under All Tasks: the days with a report, newest first, each with the areas that wrote one. The newest day is selected: its reports in the board's order of areas, each drawn as a task's text is. An id of a task in a report is a link: it opens the task in All Tasks. The switch above puts the day's reports one after the other, or one area at a time." />
), { ...SIZE, size: [1148, 860] });

export const ReportsMissing = entry("Tasks: reports, an area missing", () => (
  <ReportsPage day="2026-12-15" height={560} testID="tasks-reports-missing" fakes={REPORTS}
    note="A day on which one area wrote no report: the day's line under its title says which, and the area's place says so plainly." />
), { ...SIZE, size: [1148, 700] });

export const ReportsLong = entry("Tasks: reports, a long report", () => (
  <ReportsPage day="2026-12-14" height={720} testID="tasks-reports-long" fakes={REPORTS}
    note="A long report, with lists under items, a decision, a block of code and a numbered list: the day's details scroll, the list of days stays." />
), { ...SIZE, size: [1148, 860] });

export const ReportsBroken = entry("Tasks: reports, fields that are wrong", () => (
  <ReportsPage day="2026-12-13" height={640} testID="tasks-reports-broken" fakes={REPORTS}
    note="Two reports whose fields cannot be trusted: one whose date is not its folder's day, one with no block of fields. Both are drawn as written, under a quiet line saying what is wrong." />
), { ...SIZE, size: [1148, 780] });

export const ReportsNone = entry("Tasks: reports, none yet", () => (
  <ReportsPage day={undefined} height={400} testID="tasks-reports-none" fakes={NO_REPORTS}
    note="No report has been written yet: the list says so, and the details say where reports come from." />
), { ...SIZE, size: [1148, 540] });
