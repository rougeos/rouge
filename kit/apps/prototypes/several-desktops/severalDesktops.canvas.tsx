// Several desktops, one beside the other, and the swipe between them (T629, to judge by hand; the
// design is desktop/compositor/docs/proposals/several-desktops.md). The first entry is to try with
// two fingers on a touchpad; the second is the row held between two desktops, with the dock both
// ways.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { DESKTOPS } from "./desktops.ts";
import { DesktopsScreen, type DockWay } from "./desktopsScreen.tsx";
import { useDesktopRow, type LastStroke } from "./useDesktopRow.ts";

//
// Constants.
//

const GROUP = "Prototypes/Several desktops";

const WAYS: { value: DockWay; label: string }[] = [
  { value: "stays", label: "A: the dock stays" },
  { value: "moves", label: "B: the dock moves with the desktop" },
];

const HOW = "Swipe with two fingers sideways over the screen: the desktops follow, and where you lift decides. One swipe goes one desktop at most. The arrow keys and the dots in the bar go to a desktop as well. Past the third there is an empty one, which goes when you leave it.";

const NAMES = "The bar names the app of the desktop you come from until you lift, then the new one's. That is a choice too.";

const FAKE = "What is fake: the windows, the bar and the dock are drawn. The real desktop takes three or four fingers. The Mac lengthens a fast stroke, so the distance here only tells whether it feels too far or too near.";

//
// Props.
//

interface ValueProps {
  readonly label: string;
  readonly value: number;
  readonly unit: string;
  readonly min: number;
  readonly max: number;
  readonly step: number;
  readonly onChange: (value: number) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-4
`;

const Note = tiwi.text`
  w-[900px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Values = tiwi(Row)`
  w-[900px]
  gap-6
`;

const Field = tiwi(Column)`
  grow
  gap-1.5
`;

const FieldText = tiwi.text`
  text-xs
  text-secondary
`;

// A whole screen, drawn at four fifths so that the two are seen in one picture.
const Small = tiwi.view`
  w-[720px]
  h-[450px]
`;

const Shrunk = tiwi.view`
  w-[900px]
`;

//
// Component.
//

const Value: FC<ValueProps> = props => {
  const { label, value, unit, min, max, step, onChange } = props;
  return (
    <Field>
      <FieldText>{`${label}: ${value} ${unit}`}</FieldText>
      <Slider label={label} value={value} min={min} max={max} step={step} onChange={onChange} />
    </Field>
  );
};

function said(l: LastStroke | undefined, chosen: number): string {
  const where = `Desktop ${chosen + 1}.`;
  return l ? `${where} The last swipe: ${Math.round(Math.abs(l.travel))} pt, ${Math.round(Math.abs(l.speed))} pt a second at the lift.` : where;
}

const Try: FC = () => {
  const k = useKnobs({ dock: knob<DockWay>("stays", WAYS.map(w => w.value)), gap: 24, distance: 900, ahead: 250 });
  const row = useDesktopRow(DESKTOPS.length + 1, k.distance, k.ahead / 1000);
  return (
    <Layout>
      <SegmentedControl label="The dock" options={WAYS} value={k.dock} onChange={dock => setKnobs({ dock })} testID="desktops-dock" />
      <Note>{HOW}</Note>
      <DesktopsScreen dock={k.dock} gap={k.gap} position={row.position} chosen={row.chosen} testID="desktops" onSwipe={row.onSwipe} onGo={row.onGo} />
      <Note>{NAMES}</Note>
      <Note testID="desktops-said">{said(row.last, row.chosen)}</Note>
      <Values>
        <Value label="Between two desktops" value={k.gap} unit="pt" min={0} max={80} step={4} onChange={gap => setKnobs({ gap })} />
        <Value label="One desktop takes" value={k.distance} unit="pt" min={200} max={1600} step={50} onChange={distance => setKnobs({ distance })} />
        <Value label="A flick's speed counts for" value={k.ahead} unit="ms" min={0} max={600} step={50} onChange={ahead => setKnobs({ ahead })} />
      </Values>
      <Note>{FAKE}</Note>
    </Layout>
  );
};

export const SeveralDesktops = entry("Several desktops: to try", () => <Try />, { group: GROUP, size: [948, 862], padding: 24, keywords: ["desktop", "swipe", "gesture", "touchpad", "spaces"] });

export const SeveralDesktopsHeld = entry("Several desktops: held between two", () => (
  <Layout>
    {WAYS.map(w => (
      <Column key={w.value} className="gap-2">
        <FieldText>{w.label}</FieldText>
        <Small role="none">
          <Shrunk role="none" style={{ scale: 0.8, transformOrigin: "top left" }}>
            <DesktopsScreen dock={w.value} gap={24} position={0.45} chosen={0} testID={`desktops-${w.value}`} />
          </Shrunk>
        </Small>
      </Column>
    ))}
  </Layout>
), { group: GROUP, size: [768, 1016], padding: 24, keywords: ["desktop", "swipe", "gesture", "touchpad", "spaces"] });
