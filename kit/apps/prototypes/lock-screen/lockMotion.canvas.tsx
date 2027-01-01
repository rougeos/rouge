// How the lock screen's shafts of light move (T3116, a design round with the owner: "I find the god
// rays too static"). One lock screen at its true size, with the motions to switch between (the
// shipped one first), two accents and three speeds; or all of them side by side, small.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { GoldBackground, type LightMotion } from "@rouge-kit/lock-look";
import { LockScreen } from "./lockScreen.tsx";
import { usersOf } from "./users.ts";

//
// Constants.
//

const W = 1440;
const H = 900;

const MOTIONS: { value: LightMotion; label: string }[] = [
  { value: "shipped", label: "Today" },
  { value: "sway", label: "1 Swaying fan" },
  { value: "breathe", label: "2 Breathing rays" },
  { value: "layers", label: "3 Crossing layers" },
  { value: "mix", label: "4 Calm mix" },
];
const ACCENTS = [
  { value: "#c48a2f", label: "Gold" },
  { value: "#3b82c4", label: "Blue" },
];
const SPEEDS = [
  { value: "0.6", label: "Slower" },
  { value: "1", label: "As designed" },
  { value: "1.6", label: "Faster" },
];
const VIEWS = [
  { value: "one", label: "One, full size" },
  { value: "all", label: "All, small" },
];
/** A small one's size: three across the big one's width. */
const SMALL = { w: 448, h: 280 };

//
// Style.
//

const Page = tiwi(Column)`
  gap-2
`;

const Switches = tiwi(Row)`
  gap-6
  px-4
  pt-2
`;

const Screen = tiwi.view`
  relative
`;

const Grid = tiwi(Row)`
  flex-wrap
  gap-6
  px-4
`;

const Cell = tiwi(Column)`
  gap-2
`;

const Small = tiwi.view`
  relative
  overflow-hidden
`;

const Caption = tiwi.text`
  text-sm
  text-secondary
`;

//
// Component.
//

const LightMotions: FC = () => {
  const [motion, setMotion] = useState<LightMotion>("shipped");
  const [accent, setAccent] = useState("#c48a2f");
  const [speed, setSpeed] = useState("1");
  const [view, setView] = useState("one");
  return (
    <Page>
      <Switches>
        {view === "one" ? <SegmentedControl label="How the light moves" options={MOTIONS} value={motion} size="small" testID="light-motion" onChange={v => setMotion(v as LightMotion)} /> : null}
        <SegmentedControl label="Accent" options={ACCENTS} value={accent} size="small" testID="light-accent" onChange={setAccent} />
        <SegmentedControl label="Speed" options={SPEEDS} value={speed} size="small" testID="light-speed" onChange={setSpeed} />
        <SegmentedControl label="View" options={VIEWS} value={view} size="small" testID="light-view" onChange={setView} />
      </Switches>
      {view === "one" ? (
        <Screen style={{ w: W, h: H }}>
          <LockScreen design="d" users={usersOf(3)} w={W} h={H} background="gold" color={accent} speed={1} density="medium" cornerRadius={0} initialChosen={0} motion={motion} motionSpeed={Number(speed)} testID="light-lock" />
        </Screen>
      ) : (
        <Grid style={{ w: W }}>
          {MOTIONS.map(m => (
            <Cell key={m.value}>
              <Small style={SMALL}>
                <GoldBackground w={SMALL.w} h={SMALL.h} color={accent} speed={1} density="medium" motion={m.value} motionSpeed={Number(speed)} veil={0.3} />
              </Small>
              <Caption>{m.label}</Caption>
            </Cell>
          ))}
        </Grid>
      )}
    </Page>
  );
};

export const LockScreenLightMotion = entry("Lock screen: how the light moves (compare)", () => <LightMotions />,
  { group: "Prototypes/Desktop", size: [W, H + 48], padding: 0, center: false, background: "sunken", moving: true });
