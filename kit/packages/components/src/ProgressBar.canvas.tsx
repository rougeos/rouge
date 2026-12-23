// ProgressBar: every state, and one that counts, then copies, for its two ways to change.
import { useEffect, useState, type FC } from "react";
import { entry, variants } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { ProgressBar } from "./progressBar.tsx";
import { Row } from "./row.tsx";

//
// Constants.
//

const VALUES: Record<string, number | undefined> = {
  "Total not known": undefined,
  None: 0,
  "A little": 0.004,
  "42%": 0.42,
  "99%": 0.99,
  Done: 1,
};

/** The live one: counted for this long, then copied in steps of uneven size, as disks do. */
const COUNTING_MS = 3000;
const STEP_MS = 200;
const TOTAL_MB = 100;

type Phase = "idle" | "counting" | "copying" | "done";

//
// Style.
//

const Note = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
  mt-4
  w-[350px]
`;

const Sample = tiwi(Column)`
  gap-2
  w-[350px]
`;

const Buttons = tiwi(Row)`
  gap-2
  mt-2
`;

const Words = tiwi.text`
  text-xs
  text-secondary
  tabular-nums
`;

//
// Component.
//

const CountThenCopy: FC = () => {
  const [phase, setPhase] = useState<Phase>("idle");
  const [done, setDone] = useState(0);

  useEffect(() => {
    if (phase === "counting") {
      const timer = setTimeout(() => setPhase("copying"), COUNTING_MS);
      return () => clearTimeout(timer);
    }
    if (phase === "copying") {
      let copied = 0;
      const timer = setInterval(() => {
        copied = Math.min(TOTAL_MB, copied + 1 + ((copied * 7) % 5));
        setDone(copied);
        if (copied === TOTAL_MB) setPhase("done");
      }, STEP_MS);
      return () => clearInterval(timer);
    }
  }, [phase]);

  const start = () => {
    setDone(0);
    setPhase("counting");
  };

  return (
    <Sample>
      <ProgressBar label="Copying a folder" value={phase === "counting" ? undefined : done / TOTAL_MB} testID="progress" />
      <Words>{phase === "idle" ? "Not started" : phase === "counting" ? "Counting…" : `${done} of ${TOTAL_MB} MB`}</Words>
      <Buttons>
        <Button onPress={start}>Count, then copy</Button>
      </Buttons>
    </Sample>
  );
};

//
// Entries.
//

export const ProgressBars = entry("Progress bar", () => (
  <Preview>
    {variants(VALUES, { "350 pt": {} }, (value) => <ProgressBar label="Copying 3 items" value={value} />, { columnWidth: 350 })}
    <Note>A draft (T804). 6 pt high, the accent on fill-3, from the start; a share above none shows at least its round end. Total not known: a segment goes from end to end on a tinted track; with reduced motion the tinted track stands still, with no segment to read as a share.</Note>
  </Preview>
), { group: "Components/Progress bar", size: "content" });

export const ProgressBarLive = entry("Progress bar: count, then copy", () => (
  <Preview>
    <CountThenCopy />
  </Preview>
), { group: "Components/Progress bar", size: "content" });
