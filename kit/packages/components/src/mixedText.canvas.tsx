// Inter and monospace in the same lines, at the same size, for the owner to judge by eye (T2864). The control
// over the page changes the monospace text in place, so that a difference is seen as a movement.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";

//
// Types.
//

type Way = "same" | "today" | "matched";
type Size = "terminal" | "xs" | "sm" | "base";

//
// Constants.
//

/** Terminal's own size, and the three steps of the scale that the desktop's text has most. */
const SIZES: readonly { readonly size: Size; readonly points: number }[] = [
  { size: "terminal", points: 11 },
  { size: "xs", points: 13 },
  { size: "sm", points: 14 },
  { size: "base", points: 16 },
];

/** `today`: `text-code-xs` and `text-code-sm` are a point smaller than the text around them, at 13 and 14
 *  points alone. `matched`: Fira Code's capitals as high as Inter's (0.728 of the size against 0.705). */
const WAYS = [
  { value: "same", label: "Same Size" },
  { value: "today", label: "As Today" },
  { value: "matched", label: "3% Larger" },
];

//
// Props.
//

interface SheetProps {
  readonly appearance: "light" | "dark";
  readonly way: Way;
}

interface SampleProps {
  readonly size: Size;
  readonly points: number;
  readonly way: Way;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
  p-6
`;

const Sheets = tiwi(Row)`
  gap-5
  items-stretch
`;

const Sheet = tiwi(Column)`
  gap-5
  w-[470px]
  p-5
  rounded-xl
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-2
`;

const SampleRow = tiwi(Row)`
  gap-4
  items-baseline
`;

const SizeName = tiwi.text`
  w-9
  shrink-0
  text-xs
  text-secondary
`;

const Lines = tiwi(Column)`
  flex-1
  min-w-0
  gap-1
`;

const Line = tiwi.text`
  text-primary
  whitespace-normal

  ${{
    size: {
      terminal: `
        h-[16px]
        text-[11px]
        leading-[16px]
      `,
      xs: `
        h-[19px]
        text-[13px]
        leading-[19px]
      `,
      sm: `
        h-[20px]
        text-[14px]
        leading-[20px]
      `,
      base: `
        h-[23px]
        text-[16px]
        leading-[23px]
      `,
    },
  }}
`;

const Mono = tiwi.text`
  font-mono

  ${{
    drawn: {
      "terminal-same": "text-[11px]",
      "terminal-today": "text-[11px]",
      "terminal-matched": "text-[11.35px]",
      "xs-same": "text-[13px]",
      "xs-today": "text-[12px]",
      "xs-matched": "text-[13.4px]",
      "sm-same": "text-[14px]",
      "sm-today": "text-[13px]",
      "sm-matched": "text-[14.45px]",
      "base-same": "text-[16px]",
      "base-today": "text-[16px]",
      "base-matched": "text-[16.5px]",
    },
  }}
`;

//
// Component.
//

const Sample: FC<SampleProps> = props => {
  const { size, points, way } = props;
  const drawn = `${size}-${way}` as const;

  return (
    <SampleRow role="none">
      <SizeName>{points} pt</SizeName>
      <Lines role="none">
        <Line $size={size}>Run <Mono $drawn={drawn}>git status</Mono>, then open <Mono $drawn={drawn}>notes.md</Mono> again.</Line>
        <Line $size={size}>Build 1284 and <Mono $drawn={drawn}>1284</Mono>, 36.5 s and <Mono $drawn={drawn}>36.5 s</Mono>.</Line>
        <Line $size={size}>Hxg Hamburg <Mono $drawn={drawn}>Hxg Hamburg</Mono> Hxg Hamburg</Line>
      </Lines>
    </SampleRow>
  );
};

const TextSheet: FC<SheetProps> = props => {
  const { appearance, way } = props;

  return (
    <Sheet appearance={appearance} role="none">
      {SIZES.map(({ size, points }) => <Sample key={size} size={size} points={points} way={way} />)}
    </Sheet>
  );
};

const MixedText: FC = () => {
  const [way, setWay] = useState<Way>("same");

  return (
    <Page role="none">
      <SegmentedControl label="Monospace" options={WAYS} value={way} onChange={value => setWay(value as Way)} testID="mixed-way" />
      <Sheets role="none">
        <TextSheet appearance="light" way={way} />
        <TextSheet appearance="dark" way={way} />
      </Sheets>
    </Page>
  );
};

//
// Entries.
//

export const Mixed = entry("Inter and monospace in one line", () => <Preview><MixedText /></Preview>, { group: "Foundations/Type", size: "content", padding: 0, keywords: ["preview", "font", "mono"] });
