// The question when memory runs out (T2487), over a plain desktop that is dimmed, as the compositor
// does it. The dialog is the one that ships, in a surface as large as its own; the apps, their memory
// and what follows a press are made up.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { MemoryQuestionDialog } from "./memoryQuestionDialog.tsx";
import type { MemoryQuestionView, PausedApp } from "./pausedApps.ts";

//
// Types.
//

type Case = "two" | "twelve" | "someoneElse" | "onlyOthers" | "longName" | "ending" | "notEnough" | "roomAgain";

//
// Constants.
//

const CASES: Readonly<Record<Case, string>> = {
  two: "Two apps",
  twelve: "Twelve",
  someoneElse: "Someone else too",
  onlyOthers: "Only someone else",
  longName: "A long name",
  ending: "One is quitting",
  notEnough: "Not enough yet",
  roomAgain: "Room again",
};
const CASE_ORDER = Object.keys(CASES) as Case[];

const GB = 1e9;

const ours = (name: ApprovedApp, windowCount: number, gigabytes: number): PausedApp => ({
  id: name, name, icon: approvedIconFile(name), isEnvironment: false, windowCount, bytes: gigabytes * GB, isEnding: false, unitIds: [],
});
const other = (name: string, windowCount: number, gigabytes: number, isEnvironment = false): PausedApp => ({
  id: name, name, icon: undefined, isEnvironment, windowCount, bytes: gigabytes * GB, isEnding: false, unitIds: [],
});

const BROWSER = ours("Browser", 5, 6.4);
const VIDEOS = ours("Videos", 1, 2.1);
const TWO: MemoryQuestionView = { apps: [BROWSER, VIDEOS], otherBytes: 0, stage: "asking" };
const QUESTIONS: Readonly<Record<Case, MemoryQuestionView>> = {
  two: TWO,
  twelve: {
    ...TWO,
    apps: [
      BROWSER, other("Development Environment", 0, 3.8, true), VIDEOS, other("Blockbench", 2, 1.6), ours("Photos", 1, 1.2), ours("Mail", 3, 0.9), ours("Messages", 1, 0.61),
      ours("Music", 1, 0.48), ours("Files", 4, 0.31), ours("Calendar", 1, 0.24), ours("Notes", 2, 0.19), other("Syncthing", 0, 0.08),
    ],
  },
  someoneElse: { ...TWO, otherBytes: 3.2 * GB },
  onlyOthers: { ...TWO, apps: [], otherBytes: 9.7 * GB },
  longName: { ...TWO, apps: [other("Adventures in the Kingdom of the Seven Painted Mountains: Definitive Anniversary Edition", 1, 11.3), ...TWO.apps] },
  ending: { ...TWO, apps: [{ ...BROWSER, isEnding: true }, VIDEOS] },
  notEnough: { ...TWO, apps: [VIDEOS, ours("Photos", 1, 1.2)], stage: "notEnough" },
  roomAgain: { ...TWO, apps: [VIDEOS], stage: "roomAgain" },
};

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Screen = tiwi(Column)`
  relative
  w-[1280px]
  h-[800px]
  items-center
  justify-center
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Dimmed = tiwi.view`
  absolute
  inset-0
  bg-scrim
`;

// As large as the surface (memoryQuestion.tsx): a longer list scrolls.
const Surface = tiwi.view`
  relative
  w-[672px]
  h-[640px]
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

//
// Component.
//

const Desk: FC<{ readonly kind: Case }> = props => {
  const { kind } = props;
  const [question, setQuestion] = useState<MemoryQuestionView | undefined>(QUESTIONS[kind]);
  const change = (next: (apps: readonly PausedApp[]) => readonly PausedApp[]) => setQuestion(q => q && { ...q, apps: next(q.apps) });
  const end = ({ id }: PausedApp) => {
    change(apps => apps.map(app => app.id === id ? { ...app, isEnding: true } : app));
    setTimeout(() => {
      change(apps => apps.filter(app => app.id !== id));
      setQuestion(q => q && { ...q, stage: "roomAgain" });
    }, 900);
  };

  return (
    <Screen role="none">
      <Fakes fakes={approvedIconFakes()}>
        {question ? (
          <>
            <Dimmed role="none" />
            <Surface role="none">
              <MemoryQuestionDialog question={question} isFailed={false} onEnd={end} onResume={() => setQuestion(undefined)} />
            </Surface>
          </>
        ) : <Button onPress={() => setQuestion(QUESTIONS[kind])}>Ask Again</Button>}
      </Fakes>
    </Screen>
  );
};

//
// Entries.
//

export const OutOfMemory = entry("Out of memory", () => {
  const k = useKnobs({ case: knob<Case>("two", CASE_ORDER) });
  return (
    <Preview>
      <Page>
        <Desk key={k.case} kind={k.case} />
        <Controls role="none">
          <SegmentedControl label="Case" size="small" options={CASE_ORDER.map(c => ({ value: c, label: CASES[c] }))} value={k.case} onChange={v => setKnobs({ case: v })} />
        </Controls>
      </Page>
    </Preview>
  );
}, { group: "Desktop/Questions", size: "content" });
