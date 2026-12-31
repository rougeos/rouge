// The spinner at its sizes, in the text's color and the accent, after its wait, and showing how
// far something is (T1925).
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { ProgressBar } from "./progressBar.tsx";
import { Row } from "./row.tsx";
import { Spinner, type SpinnerSize, type SpinnerTone } from "./spinner.tsx";
import { Text } from "./text.tsx";

//
// Constants.
//

const SIZES: readonly SpinnerSize[] = [12, 16, 20, 32];
const TONES: readonly SpinnerTone[] = ["text", "accent"];
const DURATIONS = [200, 2000];

const VALUES: [string, number][] = [
  ["None", 0],
  ["A little", 0.004],
  ["42%", 0.42],
  ["99%", 0.99],
  ["Done", 1],
];

/** A share each second, in steps of uneven size, as a download gives them; it rests when done. */
const STEPS = [0.04, 0.11, 0.17, 0.31, 0.36, 0.52, 0.6, 0.66, 0.83, 0.95, 1, 1, 0];

/** As a download that is then installed: not known, the shares, and not known again. */
const LATER = [undefined, undefined, 0.15, 0.3, 0.55, 0.8, 1, undefined, undefined, undefined];

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Slot = tiwi(Row)`
  h-8
  items-center
`;

const Name = tiwi.text`
  w-16
  text-xs
  text-secondary
`;

const Selected = tiwi(Line)`
  w-72
  rounded-lg
  bg-accent
  text-accent-ink
  p-2
`;

// The accent where a person has chosen blue, with the ink it takes.
const SelectedBlue = tiwi(Selected)`
  bg-[#0a6cff]
  text-[#ffffff]
`;

const Update = tiwi(Line)`
  w-72
  rounded-lg
  bg-fill-2
  p-2
`;

const Fills = tiwi(Column)`
  grow
  gap-1
`;

//
// Component.
//

const useStep = (count: number) => {
  const [step, setStep] = useState(0);
  useEffect(() => {
    const timer = setInterval(() => setStep(s => (s + 1) % count), 1000);
    return () => clearInterval(timer);
  }, [count]);
  return step;
};

const Delay: FC = () => {
  const [load, setLoad] = useState<number>();

  useEffect(() => {
    if (load === undefined) {
      return;
    }
    const timer = setTimeout(() => setLoad(undefined), load);
    return () => clearTimeout(timer);
  }, [load]);

  return (
    <Line>
      {DURATIONS.map(duration => (
        <Button key={duration} isDisabled={load !== undefined} onPress={() => setLoad(duration)}>
          {`Load for ${duration} ms`}
        </Button>
      ))}
      <Slot>{load === undefined ? undefined : <Spinner />}</Slot>
    </Line>
  );
};

export const Sizes = entry("Spinner", () => (
  <Page>
    {TONES.map(tone => (
      <Line key={tone}>
        {SIZES.map(size => <Spinner key={size} size={size} tone={tone} />)}
      </Line>
    ))}
    <Line>
      <Spinner size={12} />
      <Text $tone="secondary">Syncing</Text>
    </Line>
  </Page>
), { group: "Components/Spinner", size: "content", moving: true });

export const Wait = entry("Spinner: the wait before it shows", () => <Delay />, { group: "Components/Spinner", size: "content" });

// Without the wait before it shows: the table is for looking at, and a picture of it is taken at once.
const Shared: FC = () => {
  const value = STEPS[useStep(STEPS.length)];
  const later = LATER[useStep(LATER.length)];

  return (
    <Page>
      {TONES.map(tone => VALUES.map(([name, share]) => (
        <Line key={`${tone}-${name}`}>
          <Name>{name}</Name>
          {SIZES.map(size => <Spinner isImmediate key={size} size={size} tone={tone} value={share} />)}
        </Line>
      )))}
      <Line>
        <Name>Live</Name>
        {SIZES.map(size => <Spinner isImmediate key={size} size={size} value={value} />)}
        {SIZES.map(size => <Spinner isImmediate key={size} size={size} tone="accent" value={value} />)}
      </Line>
      <Line>
        <Name>Later</Name>
        {SIZES.map(size => <Spinner isImmediate key={size} size={size} value={later} />)}
        {SIZES.map(size => <Spinner isImmediate key={size} size={size} tone="accent" value={later} />)}
      </Line>
      <Update>
        <Spinner isImmediate size={20} tone="accent" value={value} />
        <Fills>
          <Text>Notes</Text>
          <Text $tone="secondary">Updating</Text>
        </Fills>
        <view style={{ w: 80 }}>
          <ProgressBar label="Updating Notes" value={value} />
        </view>
      </Update>
      {[Selected, SelectedBlue].map((Row, i) => (
        <Row key={i}>
          <Spinner isImmediate value={value} />
          <Spinner isImmediate />
          <text>Selected row</text>
        </Row>
      ))}
    </Page>
  );
};

export const Shares = entry("Spinner: shares", () => <Shared />, { group: "Components/Spinner", size: "content", moving: true });
