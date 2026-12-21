// The animated number (T283, D201): a counter, a countdown and a price, each with steady width
// off and on side by side, and one at each size of the text ladder.
import { useEffect, useRef, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { AnimatedNumber } from "./animatedNumber.tsx";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Row } from "./row.tsx";
import { Text } from "./text.tsx";

//
// Constants.
//

const COUNTDOWN_MS = 2 * 60 * 1000;

const SIZES = ["xs", "sm", "base", "lg", "xl"] as const;

//
// Props.
//

interface DemoProps {
  readonly hasSteadyWidth?: boolean;
  /** The number's test id; its buttons' are this with `-inc`, `-dec`, `-up`, `-down`, `-new`. */
  readonly testID?: string;
}

interface SideBySideProps {
  readonly title: string;
  /** The demos' test ids: this with `-off` and `-on`. */
  readonly testID: string;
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

const SizeName = tiwi.text`
  text-xs
  text-tertiary
  w-10
`;

//
// Component.
//

const Counter: FC<DemoProps> = props => {
  const { hasSteadyWidth, testID } = props;
  const [count, setCount] = useState(8);

  return (
    <Demo>
      <Line>
        <Text $size="lg" $tone="inherit">Unread</Text>
        <AnimatedNumber value={count} hasSteadyWidth={hasSteadyWidth} testID={testID} />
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
  const { hasSteadyWidth, testID } = props;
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
        <AnimatedNumber value={Math.ceil(left / 1000)} format={{ kind: "clock", pattern: "mm:ss" }} direction="down" hasSteadyWidth={hasSteadyWidth} testID={testID} />
      </Line>
      <Controls>
        <Button onPress={() => setIsRunning((r) => !r)}>{isRunning ? "Pause" : "Resume"}</Button>
        <Button onPress={() => { setIsRunning(false); setLeft(COUNTDOWN_MS); }}>Reset</Button>
      </Controls>
    </Demo>
  );
};

const Price: FC<DemoProps> = props => {
  const { hasSteadyWidth, testID } = props;
  const [price, setPrice] = useState(19.99);

  return (
    <Demo>
      <Line>
        <Text $size="lg" $tone="inherit">Total</Text>
        <AnimatedNumber value={price} format={{ kind: "currency", currency: "USD", fractionDigits: 2 }} locale="en-US" hasSteadyWidth={hasSteadyWidth} testID={testID} />
      </Line>
      <Controls>
        <Button testID={testID && `${testID}-new`} onPress={() => setPrice(Math.round(Math.random() * 10 ** (1 + Math.floor(Math.random() * 4)) * 100) / 100)}>New price</Button>
      </Controls>
    </Demo>
  );
};

const SideBySide: FC<SideBySideProps> = props => {
  const { title, testID, demo: Shown } = props;

  return (
    <Section>
      <Text $weight="semibold">{title}</Text>
      <Columns>
        <Column>
          <Caption>Steady width off (the default)</Caption>
          <Shown testID={`${testID}-off`} />
        </Column>
        <Column>
          <Caption>Steady width on</Caption>
          <Shown hasSteadyWidth testID={`${testID}-on`} />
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

//
// Entries.
//

export const AnimatedNumbers = entry("Animated number", () => (
  <Page>
    <Notes>
      <Note>What to look at: a digit that changes rolls out and its replacement rolls in, upward when the value grows and downward when it shrinks (the countdown always rolls down); digits that do not change stay still; a change in the count of digits (9 to 10, 1,000 to 999) slides the rest without a jump. Steady width off: the text's width follows each digit's own width, and the words after it slide. Steady width on (tabular figures): only a change in the count of digits moves anything. Nothing rolls when the number first appears. With reduced motion, nothing travels and the digits keep a short fade.</Note>
      <Note>Proposals to judge, one a line:</Note>
      <Note>1. The spring: the design's spring-settle, 0.35 s, overshoot under 1%.</Note>
      <Note>2. The roll's fade points: the leaving digit now stays whole until it has travelled 30% of the line and fades out over the rest, and the entering one shows from 30% of its way in (before: the leaving one faded at once and was gone by 70% of its way, about 80 ms into the roll, and the entering one was hidden until 45%: the leaving digit read as not moving).</Note>
      <Note>3. Steady width off by default.</Note>
      <Note>4. The 350 ms window: a change less than 350 ms after the last one swaps the whole number at once, so a number changing faster than it can roll is readable in every frame (press +1 quickly to see it); rolling resumes when changes slow down.</Note>
    </Notes>
    <SideBySide title="A counter" testID="counter" demo={Counter} />
    <SideBySide title="A countdown (mm:ss)" testID="countdown" demo={Countdown} />
    <SideBySide title="A price" testID="price" demo={Price} />
  </Page>
), { group: "Components/Animated number", size: "content" });

export const AnimatedNumberSizes = entry("Animated number sizes", () => (
  <Page>
    <Note>The text ladder, xs to xl: steady width off, then on. The number takes the size of the text around it, or the size it is given, as Text does.</Note>
    <AtEachSize />
  </Page>
), { group: "Components/Animated number", size: "content" });
