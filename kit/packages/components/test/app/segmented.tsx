// The segmented control's pill (T1893): the fixture of the behaviour part `segmented`
// (../segmented.py). Each control is named by its testID; the buttons change what the app says.
import { useEffect, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { calendar, clock } from "@rouge-kit/icons";
import { Column, SegmentedControl, type SegmentOption } from "../../src/index.ts";

//
// Constants.
//

const RANGES: SegmentOption<string>[] = ["day", "week", "month", "quarter", "year"].map(value => ({ value, label: value }));
const UNEQUAL: SegmentOption<string>[] = [
  { value: "a", label: "A" },
  { value: "b", label: "A much longer segment" },
  { value: "c", label: "Middle" },
];
const ICONS: SegmentOption<string>[] = [
  { value: "calendar", label: "Calendar", icon: calendar, isIconOnly: true },
  { value: "clock", label: "Clock", icon: clock, isIconOnly: true },
];
const ONE_OFF: SegmentOption<string>[] = [
  { value: "one", label: "One" },
  { value: "two", label: "Two", isDisabled: true },
  { value: "three", label: "Three" },
];
const SHORT: SegmentOption<string>[] = [{ value: "one", label: "One" }, { value: "two", label: "Two" }];
const LONG: SegmentOption<string>[] = [{ value: "one", label: "The first of them" }, { value: "two", label: "Two" }];

//
// Props.
//

interface PlainButtonProps {
  readonly id: string;
  readonly onPress: () => void;
}

interface PageProps {
  readonly range: string;
  readonly onRange: (range: string) => void;
  readonly onFresh: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
  p-3
  w-full
  h-full
`;

const Buttons = tiwi.view`
  flex
  flex-row
  gap-2
`;

const ButtonBox = tiwi.view`
  h-6
  px-2
  rounded
  bg-gray-200
`;

const Caption = tiwi.text`
  text-xs
`;

// A control of equal segments takes the width of the column it is in.
const Wide = tiwi.view`
  flex
  flex-col
  w-100
`;

const Fill = tiwi.view`
  flex
  flex-col
  w-full
`;

//
// Component.
//

const PlainButton: FC<PlainButtonProps> = props => {
  const { id, onPress } = props;

  return (
    <ButtonBox testID={id} role="button" aria-label={id} onPress={onPress}>
      <Caption>{id}</Caption>
    </ButtonBox>
  );
};

const Page: FC<PageProps> = props => {
  const { range, onRange, onFresh } = props;
  const [isMounted, setIsMounted] = useState(false);
  const [isRenamed, setIsRenamed] = useState(false);
  const [asked, setAsked] = useState(0);
  const [taken, setTaken] = useState("one");

  // An app that takes a choice and, a moment later, gives it up again.
  useEffect(() => {
    if (taken === "one") return;
    const timer = setTimeout(() => setTaken("one"), 120);
    return () => clearTimeout(timer);
  }, [taken]);

  return (
    <Layout>
      <Buttons>
        <PlainButton id="choose" onPress={() => onRange("year")} />
        <PlainButton id="reset" onPress={() => onRange("day")} />
        <PlainButton id="mount" onPress={() => setIsMounted(true)} />
        <PlainButton id="rename" onPress={() => setIsRenamed(r => !r)} />
        <PlainButton id="fresh" onPress={onFresh} />
      </Buttons>
      <Wide>
        <SegmentedControl testID="eq" label="Range" hasEqualSegments options={RANGES} value={range} onChange={onRange} />
      </Wide>
      <SegmentedControl testID="own" label="Unequal" options={UNEQUAL} defaultValue="a" />
      <SegmentedControl testID="icons" label="Icons" options={ICONS} defaultValue="clock" />
      <SegmentedControl testID="off" label="One disabled" options={ONE_OFF} defaultValue="one" />
      <SegmentedControl testID="refuse" label="Refused" options={SHORT} value="one" onChange={() => setAsked(n => n + 1)} />
      <Caption testID="asked">{`asked: ${asked}`}</Caption>
      <SegmentedControl testID="back" label="Given up" options={SHORT} value={taken} onChange={setTaken} />
      <SegmentedControl testID="opts" label="Renamed" options={isRenamed ? LONG : SHORT} defaultValue="two" />
      {isMounted ? <SegmentedControl testID="late" label="Late" options={UNEQUAL} defaultValue="c" /> : undefined}
      <Fill>
        <SegmentedControl testID="fill" label="Fill" hasEqualSegments options={RANGES} defaultValue="month" />
      </Fill>
    </Layout>
  );
};

const App: FC = () => {
  const [round, setRound] = useState(0);
  // Kept when everything else is drawn anew.
  const [range, setRange] = useState("day");

  return <Page key={round} range={range} onRange={setRange} onFresh={() => setRound(n => n + 1)} />;
};

render(<App />);
