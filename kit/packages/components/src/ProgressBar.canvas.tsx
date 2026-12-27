// ProgressBar: every state, and one that gets a new share each second, at a sidebar's width and a
// dialog's.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { ProgressBar } from "./progressBar.tsx";
import { Row } from "./row.tsx";
import { Switch } from "./switch.tsx";

//
// Constants.
//

const VALUES: [string, number | undefined][] = [
  ["Total not known", undefined],
  ["None", 0],
  ["A little", 0.004],
  ["42%", 0.42],
  ["99%", 0.99],
  ["Done", 1],
];

const WIDTHS = [160, 400];

/** The live one: a new share each second, in steps of uneven size, as disks give them. It rests a
 *  few seconds when done and starts again. */
const STEPS = [0.04, 0.11, 0.17, 0.31, 0.36, 0.52, 0.6, 0.66, 0.83, 0.95, 1, 1, 1, 0];

//
// Style.
//

const Sample = tiwi(Column)`
  gap-4
`;

const State = tiwi(Row)`
  items-center
  gap-4
`;

const Name = tiwi.text`
  w-28
  text-xs
  text-secondary
`;

const Words = tiwi.text`
  text-xs
  text-secondary
  tabular-nums
`;

//
// Component.
//

const Live: FC = () => {
  const [step, setStep] = useState(0);
  const [isUnknown, setIsUnknown] = useState(false);

  useEffect(() => {
    const timer = setInterval(() => setStep((s) => (s + 1) % STEPS.length), 1000);
    return () => clearInterval(timer);
  }, []);

  return (
    <Sample>
      {WIDTHS.map((width) => (
        <State key={width}>
          <Name>{`Live, ${width} pt`}</Name>
          <view style={{ w: width }}>
            <ProgressBar label="Copying a folder" value={isUnknown ? undefined : STEPS[step]} testID={`live-${width}`} />
          </view>
        </State>
      ))}
      <State>
        <Name />
        <Words>{isUnknown ? "Counting…" : `${Math.round(STEPS[step]! * 100)} of 100 MB`}</Words>
      </State>
      <Switch isChecked={isUnknown} onChange={setIsUnknown} testID="unknown">Total not known</Switch>
    </Sample>
  );
};

//
// Entries.
//

export const ProgressBars = entry("Progress bar", () => (
  <Preview>
    <Sample>
      <Live />
      {VALUES.map(([name, value]) => (
        <State key={name}>
          <Name>{name}</Name>
          {WIDTHS.map((width) => (
            <view key={width} style={{ w: width }}>
              <ProgressBar label="Copying 3 items" value={value} />
            </view>
          ))}
        </State>
      ))}
    </Sample>
  </Preview>
// (Moving: the live one, and those whose total is not known, never rest.)
), { group: "Components/Progress bar", size: "content", moving: true });
