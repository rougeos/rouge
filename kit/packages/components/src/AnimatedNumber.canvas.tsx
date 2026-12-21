// The animated number (T283, D201): a counter, a countdown and a price, each with steady width
// off and on side by side, and one at each size of the text ladder; knobs for the blur that goes
// with the roll's fade.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { AnimatedNumber, type AnimatedNumberProps } from "./animatedNumber.tsx";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Slider } from "./slider.tsx";
import { Text } from "./text.tsx";

//
// Constants.
//

const COUNTDOWN_MS = 2 * 60 * 1000;

const SIZES = ["xs", "sm", "base", "lg", "xl"] as const;

// The radii the blur knob steps through: by the text's size (the default), by the digit's box
// (the rule before), then points.
const RADII = ["byText", "bySize", 1, 2, 3, 4, 6, 8, 12] as const;

const RADIUS_NAMES = { byText: "by the text's size", bySize: "by the digit's box" } as const;

const FADES = [
  { value: "blur", label: "Blur fade" },
  { value: "plain", label: "Plain fade" },
] as const;

const WHILE_ROLLING = [
  { value: "retarget", label: "Retarget" },
  { value: "queue", label: "Queue" },
] as const;

// The fast counter's paces: every frame, and ten times a second.
const PACES = { frame: 16, tenth: 100 } as const;

// How the blur trails the fade: the blur is the radius × (1 − the fade's progress)^n.
const TRAILS = [
  { value: "1", label: "In step" },
  { value: "2", label: "Trailing" },
  { value: "3", label: "Late" },
] as const;

const CLIPS = [
  { value: "unclipped", label: "Unclipped" },
  { value: "clipped", label: "Clipped to the line" },
] as const;

//
// Props.
//

interface DemoProps {
  readonly blurFade: NonNullable<AnimatedNumberProps["blurFade"]>;
  readonly isClipped: boolean;
  readonly whileRolling: NonNullable<AnimatedNumberProps["whileRolling"]>;
  readonly blurTrail: NonNullable<AnimatedNumberProps["blurTrail"]>;
  readonly hasSteadyWidth?: boolean;
  /** The number's test id; its buttons' are this with `-inc`, `-dec`, `-up`, `-down`, `-new`. */
  readonly testID?: string;
}

interface SideBySideProps {
  readonly title: string;
  /** The demos' test ids: this with `-off` and `-on`. */
  readonly testID: string;
  readonly blurFade: NonNullable<AnimatedNumberProps["blurFade"]>;
  readonly isClipped: boolean;
  readonly whileRolling: NonNullable<AnimatedNumberProps["whileRolling"]>;
  readonly blurTrail: NonNullable<AnimatedNumberProps["blurTrail"]>;
  readonly demo: FC<DemoProps>;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-8
  p-2
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[720px]
`;

const Notes = tiwi(Column)`
  gap-2
`;

const Section = tiwi(Column)`
  gap-3
`;

const Columns = tiwi(Row)`
  gap-12
`;

const Demo = tiwi(Column)`
  gap-3
  w-[320px]
`;

const Line = tiwi(Row)`
  items-center
  gap-1.5
  text-lg
  text-primary
`;

const Controls = tiwi(Row)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-tertiary
`;

const Sizes = tiwi(Column)`
  gap-3
`;

const SizeRow = tiwi(Row)`
  items-center
  gap-4
`;

const Knobs = tiwi(Row)`
  flex-wrap
  items-center
  gap-5
  w-[760px]
`;

const RadiusKnob = tiwi(Column)`
  gap-1
  w-[240px]
`;

const SizeName = tiwi.text`
  text-xs
  text-tertiary
  w-10
`;

//
// Component.
//

const Counter: FC<DemoProps> = props => {
  const { blurFade, isClipped, whileRolling, blurTrail, hasSteadyWidth, testID } = props;
  const [count, setCount] = useState(8);

  return (
    <Demo>
      <Line>
        <Text $size="lg" $tone="inherit">Unread</Text>
        <AnimatedNumber value={count} blurFade={blurFade} isClipped={isClipped} whileRolling={whileRolling} blurTrail={blurTrail} hasSteadyWidth={hasSteadyWidth} testID={testID} />
        <Text $size="lg" $tone="inherit">messages</Text>
      </Line>
      <Controls>
        <Button testID={testID && `${testID}-dec`} onPress={() => setCount((c) => c - 1)}>−1</Button>
        <Button testID={testID && `${testID}-inc`} onPress={() => setCount((c) => c + 1)}>+1</Button>
        <Button testID={testID && `${testID}-up`} onPress={() => setCount((c) => c + 1000)}>+1,000</Button>
        <Button testID={testID && `${testID}-down`} onPress={() => setCount((c) => c - 1000)}>−1,000</Button>
      </Controls>
    </Demo>
  );
};

// A countdown that keeps time from a deadline, not by counting ticks: each tick is scheduled for
// the moment the shown second changes, so a late timer never makes the clock drift.
const Countdown: FC<DemoProps> = props => {
  const { blurFade, isClipped, whileRolling, blurTrail, hasSteadyWidth, testID } = props;
  const [left, setLeft] = useState(COUNTDOWN_MS);
  const [isRunning, setIsRunning] = useState(true);
  const deadline = useRef(performance.now() + COUNTDOWN_MS);

  useEffect(() => {
    if (!isRunning) {
      return undefined;
    }
    deadline.current = performance.now() + left;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const tick = () => {
      const now = Math.max(0, deadline.current - performance.now());
      setLeft(now);
      if (now > 0) {
        timer = setTimeout(tick, (now % 1000) + 5);
      }
    };
    timer = setTimeout(tick, (left % 1000) + 5);
    return () => clearTimeout(timer);
    // Started again only when it is paused or resumed; `left` is read as it is then.
  }, [isRunning]);

  return (
    <Demo>
      <Line>
        <Text $size="lg" $tone="inherit">Time left</Text>
        <AnimatedNumber value={Math.ceil(left / 1000)} format={{ kind: "clock", pattern: "mm:ss" }} direction="down" blurFade={blurFade} isClipped={isClipped} whileRolling={whileRolling} blurTrail={blurTrail} hasSteadyWidth={hasSteadyWidth} testID={testID} />
      </Line>
      <Controls>
        <Button onPress={() => setIsRunning((r) => !r)}>{isRunning ? "Pause" : "Resume"}</Button>
        <Button onPress={() => { setIsRunning(false); setLeft(COUNTDOWN_MS); }}>Reset</Button>
      </Controls>
    </Demo>
  );
};

const Price: FC<DemoProps> = props => {
  const { blurFade, isClipped, whileRolling, blurTrail, hasSteadyWidth, testID } = props;
  const [price, setPrice] = useState(19.99);

  return (
    <Demo>
      <Line>
        <Text $size="lg" $tone="inherit">Total</Text>
        <AnimatedNumber value={price} format={{ kind: "currency", currency: "USD", fractionDigits: 2 }} locale="en-US" blurFade={blurFade} isClipped={isClipped} whileRolling={whileRolling} blurTrail={blurTrail} hasSteadyWidth={hasSteadyWidth} testID={testID} />
      </Line>
      <Controls>
        <Button testID={testID && `${testID}-new`} onPress={() => setPrice(Math.round(Math.random() * 10 ** (1 + Math.floor(Math.random() * 4)) * 100) / 100)}>New price</Button>
      </Controls>
    </Demo>
  );
};

// A counter that changes faster than a digit can roll: every frame, or ten times a second.
const FastCounter: FC<DemoProps> = props => {
  const { blurFade, isClipped, whileRolling, blurTrail, hasSteadyWidth, testID } = props;
  const [count, setCount] = useState(0);
  const [pace, setPace] = useState<keyof typeof PACES | undefined>(undefined);

  useEffect(() => {
    if (!pace) {
      return undefined;
    }
    const timer = setInterval(() => setCount((c) => c + 1), PACES[pace]);
    return () => clearInterval(timer);
  }, [pace]);

  return (
    <Demo>
      <Line>
        <Text $size="lg" $tone="inherit">Count</Text>
        <AnimatedNumber value={count} blurFade={blurFade} isClipped={isClipped} whileRolling={whileRolling} blurTrail={blurTrail} hasSteadyWidth={hasSteadyWidth} testID={testID} />
      </Line>
      <Controls>
        <Button onPress={() => setPace("frame")}>Every frame</Button>
        <Button onPress={() => setPace("tenth")}>10 a second</Button>
        <Button onPress={() => setPace(undefined)}>Stop</Button>
      </Controls>
    </Demo>
  );
};

const SideBySide: FC<SideBySideProps> = props => {
  const { title, testID, blurFade, isClipped, whileRolling, blurTrail, demo: Shown } = props;

  return (
    <Section>
      <Text $weight="semibold">{title}</Text>
      <Columns>
        <Column>
          <Caption>Steady width off (the default)</Caption>
          <Shown blurFade={blurFade} isClipped={isClipped} whileRolling={whileRolling} blurTrail={blurTrail} testID={`${testID}-off`} />
        </Column>
        <Column>
          <Caption>Steady width on</Caption>
          <Shown blurFade={blurFade} isClipped={isClipped} whileRolling={whileRolling} blurTrail={blurTrail} hasSteadyWidth testID={`${testID}-on`} />
        </Column>
      </Columns>
    </Section>
  );
};

const AtEachSize: FC = () => {
  const [value, setValue] = useState(1204);

  return (
    <Sizes>
      {SIZES.map((size) => (
        <SizeRow key={size}>
          <SizeName>{size}</SizeName>
          <AnimatedNumber value={value} size={size} />
          <AnimatedNumber value={value} size={size} hasSteadyWidth />
        </SizeRow>
      ))}
      <Controls>
        <Button onPress={() => setValue((v) => v + 1)}>+1</Button>
        <Button onPress={() => setValue((v) => v - 1)}>−1</Button>
        <Button onPress={() => setValue((v) => v + 1000)}>+1,000</Button>
        <Button onPress={() => setValue((v) => v - 1000)}>−1,000</Button>
      </Controls>
    </Sizes>
  );
};

// The page, with its knobs: a blur fade or a plain one, the blur's radius, and the clip.
const AnimatedNumbersPage: FC = () => {
  const k = useKnobs({
    fade: knob<"blur" | "plain">("blur", ["blur", "plain"]),
    radius: knob<number>(0),
    clip: knob<"unclipped" | "clipped">("unclipped", ["unclipped", "clipped"]),
    whileRolling: knob<"retarget" | "queue">("retarget", ["retarget", "queue"]),
    trail: knob<"1" | "2" | "3">("2", ["1", "2", "3"]),
  });
  const blurTrail = Number(k.trail) as 1 | 2 | 3;
  const radius = RADII[Math.round(k.radius)] ?? "byText";
  const blurFade = k.fade === "plain" ? "none" : radius;
  const isClipped = k.clip === "clipped";

  return (
    <Page>
      <Notes>
        <Note>What to look at: a digit that changes rolls out and its replacement rolls in, upward when the value grows and downward when it shrinks (the countdown always rolls down); digits that do not change stay still; a change in the count of digits (9 to 10, 1,000 to 999) slides the rest without a jump. Steady width off: the text's width follows each digit's own width, and the words after it slide. Steady width on (tabular figures): only a change in the count of digits moves anything. Nothing rolls when the number first appears. With reduced motion, nothing travels or blurs and the digits keep a short fade.</Note>
        <Note>Proposals to judge, one a line:</Note>
        <Note>1. The spring: the design's spring-settle, 0.35 s, overshoot under 1%.</Note>
        <Note>2. The roll's fade points: the leaving digit now stays whole until it has travelled 30% of the line and fades out over the rest, and the entering one shows from 30% of its way in (before: the leaving one faded at once and was gone by 70% of its way, about 80 ms into the roll, and the entering one was hidden until 45%: the leaving digit read as not moving).</Note>
        <Note>3. Steady width off by default.</Note>
        <Note>4. Each digit rolls on its own: changes to different digits run together, whatever the others are doing (the 350 ms window that swapped the whole number is gone). A digit that changes again while it is still rolling: Retarget (shown first) puts the new digit on the digit rolling in, so the number is always the latest; Queue lets the roll finish, then rolls to the latest digit (only the latest is kept, so it is never more than one roll behind and ends on the value; meanwhile the digits may show a mix of two values, 19 for an instant between 9 and 10). Press +1 quickly, or run the fast counter.</Note>
        <Note>5. The blur fade (the default): a digit blurs as it fades, the leaving one blurring as it goes and the entering one sharpening as it comes in, on the fade's own timing. New, proposed: by the text's size, two thirds of the font size (12 points for these 18-point numbers, the strength you found right; 8.7 points at 13-point text; never more than 12). The rule before, by the digit's box (an eighth of its smaller side, at least 2 points), gave every size on the ladder 2 points. Compare them on the slider (by the text's size, by the digit's box, then fixed radii), and with a plain fade.</Note>
        <Note>6. Unclipped (shown first; which is the default is yours to say): the digits roll and blur beyond the line, over what is above and below it; nothing around them moves. Clipped: a digit is seen only inside the line, as before.</Note>
        <Note>7. The blur trails the fade (new, for 'like a puff of smoke'): the blur is the radius × (1 − the fade's progress)^n. In step (n = 1, as before): at half opacity, half the radius. Trailing (n = 2, the proposed default for every blur fade): at half opacity a quarter of it, so a digit has mostly faded before it blurs wide, and comes in nearly sharp. Late (n = 3): an eighth at half opacity.</Note>
      </Notes>
      <Knobs>
        <SegmentedControl label="Fade" options={[...FADES]} value={k.fade} size="small" testID="an-fade" onChange={(v) => setKnobs({ fade: v })} />
        <RadiusKnob>
          <Caption>{`Blur radius: ${typeof radius === "number" ? `${radius} pt` : RADIUS_NAMES[radius]}`}</Caption>
          <Slider label="Blur radius" value={k.radius} min={0} max={RADII.length - 1} step={1} size="small" isDisabled={k.fade === "plain"} testID="an-radius" onChange={(v) => setKnobs({ radius: v })} />
        </RadiusKnob>
        <SegmentedControl label="Blur trail" options={[...TRAILS]} value={k.trail} size="small" isDisabled={k.fade === "plain"} testID="an-trail" onChange={(v) => setKnobs({ trail: v })} />
        <SegmentedControl label="While rolling" options={[...WHILE_ROLLING]} value={k.whileRolling} size="small" testID="an-while" onChange={(v) => setKnobs({ whileRolling: v })} />
        <SegmentedControl label="Clip" options={[...CLIPS]} value={k.clip} size="small" testID="an-clip" onChange={(v) => setKnobs({ clip: v })} />
      </Knobs>
      <SideBySide title="A counter" testID="counter" blurFade={blurFade} isClipped={isClipped} whileRolling={k.whileRolling} blurTrail={blurTrail} demo={Counter} />
      <SideBySide title="A countdown (mm:ss)" testID="countdown" blurFade={blurFade} isClipped={isClipped} whileRolling={k.whileRolling} blurTrail={blurTrail} demo={Countdown} />
      <SideBySide title="A price" testID="price" blurFade={blurFade} isClipped={isClipped} whileRolling={k.whileRolling} blurTrail={blurTrail} demo={Price} />
      <SideBySide title="A fast counter" testID="fast" blurFade={blurFade} isClipped={isClipped} whileRolling={k.whileRolling} blurTrail={blurTrail} demo={FastCounter} />
    </Page>
  );
};

//
// Entries.
//

export const AnimatedNumbers = entry("Animated number", () => <AnimatedNumbersPage />, { group: "Components/Animated number", size: "content" });

export const AnimatedNumberSizes = entry("Animated number sizes", () => (
  <Page>
    <Note>The text ladder, xs to xl: steady width off, then on. The number takes the size of the text around it, or the size it is given, as Text does.</Note>
    <AtEachSize />
  </Page>
), { group: "Components/Animated number", size: "content" });
