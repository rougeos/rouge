// The animated number (test/animated_number.py): three numbers on one value, on white, each in a
// row between two texts, so that a check can read where the digits and their neighbors are drawn
// in every frame. Their digits blur by the text's size (the default: 12 points at text-xl).
//   an        as a caller writes it, with no option: proportional figures, unclipped, a place
//             that changes while it rolls queues; between an-before ("Total") and an-after
//   as        steady width (tabular figures), clipped to its line
//   ar        a place that changes while it rolls retargets (whileRolling="retarget")
//   am        mounted by am-show, after the app's first frame (in an animated batch)
// Their digits are an-<place>-r<n> (as-…, ar-…, am-…; the recorder names each by its text).
// Buttons:
//   b-inc +1, b-dec -1, b-ten +10, b-jump +1000, b-nine sets 9, b-thousand sets 1234;
//   b-burst 200 changes in one second (one every 5 ms), to scattered values, ending on 1234;
//   b-frames a count by one every 16 ms for one second (1175 to 1234);
//   b-fresh draws both again from nothing at their value (a fresh render, at once);
//   am-show mounts the third number.
// And the blur fade on things that are not digits, shown and hidden by bf-toggle (bf-fresh shows
// them again at once, from nothing), each fading in and out over 600 ms:
//   bf-panel  300 by 200 points, blur-fade (by size: 12 points)
//   bf-box    64 points square, blur-fade-4
//   bf-blur   40 points square, enter-blur exit-blur (a blur fade by size: 5 points)
//   bf-plain  64 points square, a plain fade
// bf-no-blur turns every blur fade here off, digits included (plain fades), for measuring what
// the blur costs.
// And, below the buttons, three numbers at rest, each beside the same text as plain text, for
// their widths (T360): aw-plain (1,204) and aw-plain-text; aw-prefix ($1,204, a prefix) and
// aw-prefix-text; aw-steady (1,204, steady width) and aw-steady-text (tabular figures).
import { useState, type FC } from "react";
import { instantly, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AnimatedNumber, Button, Column, Row } from "../../src/index.ts";

//
// Props.
//

interface NumberLineProps {
  readonly value: number;
  readonly isPlain: boolean;
  readonly hasSteadyWidth?: boolean;
  readonly isClipped?: boolean;
  readonly whileRolling?: "retarget" | "queue";
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-6
  bg-white
  w-full
  h-full
`;

// Apart by more than an unclipped roll reaches (a line, and its blur) and the check's margin
// above and below a line (animated_number.py).
const Numbers = tiwi(Column)`
  gap-16
`;

const Line = tiwi(Row)`
  items-center
  gap-1
  text-xl
  text-primary
`;

const Words = tiwi.text`
  text-xl
  text-primary
`;

const Faders = tiwi(Row)`
  items-start
  gap-6
  h-[200px]
`;

// A fade of 600 ms each way, so that a check reads many frames of it.
const Panel = tiwi.view`
  w-[300px]
  h-[200px]
  rounded-xl
  bg-fill-3
  enter-fade
  exit-fade
  duration-600
  ease-out

  ${{
    blur: {
      size: `blur-fade`,
      none: `blur-fade-none`,
    },
  }}
`;

const Square = tiwi.view`
  size-16
  rounded-lg
  bg-black
  enter-fade
  exit-fade
  duration-600
  ease-out

  ${{
    blur: {
      four: `blur-fade-4`,
      none: ``,
    },
  }}
`;

const BlurSquare = tiwi.view`
  size-10
  rounded-lg
  bg-black
  enter-blur
  exit-blur
  duration-600
  ease-out

  ${{
    blur: {
      size: ``,
      none: `blur-fade-none`,
    },
  }}
`;

const Buttons = tiwi(Row)`
  flex-wrap
  gap-2
`;

const Widths = tiwi(Row)`
  items-center
  gap-4
  text-xl
  text-primary
`;

const TabularWords = tiwi.text`
  text-xl
  text-primary
  tabular-nums
`;

//
// Component.
//

const NumberLine: FC<NumberLineProps> = props => {
  const { value, isPlain, hasSteadyWidth, isClipped, whileRolling, testID } = props;

  return (
    <Line>
      <Words testID={`${testID}-before`}>Total</Words>
      <AnimatedNumber value={value} blurFade={isPlain ? "none" : undefined} hasSteadyWidth={hasSteadyWidth} isClipped={isClipped} whileRolling={whileRolling} testID={testID} />
      <Words testID={`${testID}-after`}>items</Words>
    </Line>
  );
};

const App: FC = () => {
  const [value, setValue] = useState(9);
  const [generation, setGeneration] = useState(0);
  const [isThirdShown, setIsThirdShown] = useState(false);
  const [areFadersShown, setAreFadersShown] = useState(false);
  const [faders, setFaders] = useState(0);
  const [isPlain, setIsPlain] = useState(false);
  // `count` changes, one every `every` ms, each to `at(i)`, the last to 1234.
  const run = (count: number, every: number, at: (i: number) => number) => {
    Array.from({ length: count }, (_, i) => setTimeout(() => setValue(i === count - 1 ? 1234 : at(i)), every * (i + 1)));
  };

  return (
    <Page>
      <Numbers key={generation}>
        <NumberLine value={value} isPlain={isPlain} testID="an" />
        <NumberLine value={value} isPlain={isPlain} hasSteadyWidth isClipped testID="as" />
        <NumberLine value={value} isPlain={isPlain} whileRolling="retarget" testID="ar" />
      </Numbers>
      {isThirdShown ? <NumberLine value={value} isPlain={isPlain} testID="am" /> : undefined}
      <Faders key={`faders-${faders}`}>
        {areFadersShown && <Panel $blur={isPlain ? "none" : "size"} testID="bf-panel" />}
        {areFadersShown && <Square $blur={isPlain ? "none" : "four"} testID="bf-box" />}
        {areFadersShown && <BlurSquare $blur={isPlain ? "none" : "size"} testID="bf-blur" />}
        {areFadersShown && <Square $blur="none" testID="bf-plain" />}
      </Faders>
      <Buttons>
        <Button testID="b-inc" onPress={() => setValue((v) => v + 1)}>+1</Button>
        <Button testID="b-dec" onPress={() => setValue((v) => v - 1)}>−1</Button>
        <Button testID="b-ten" onPress={() => setValue((v) => v + 10)}>+10</Button>
        <Button testID="b-jump" onPress={() => setValue((v) => v + 1000)}>+1000</Button>
        <Button testID="b-nine" onPress={() => setValue(9)}>9</Button>
        <Button testID="b-thousand" onPress={() => setValue(1234)}>1234</Button>
        <Button testID="b-burst" onPress={() => run(200, 5, (i) => 1000 + ((i * 7919) % 9000))}>Burst</Button>
        <Button testID="b-frames" onPress={() => run(60, 16, (i) => 1175 + i)}>Every frame</Button>
        <Button testID="b-fresh" onPress={() => instantly(() => setGeneration((g) => g + 1))}>Fresh</Button>
        <Button testID="am-show" onPress={() => setIsThirdShown(true)}>Show</Button>
        <Button testID="bf-toggle" onPress={() => setAreFadersShown((s) => !s)}>Faders</Button>
        <Button testID="bf-no-blur" onPress={() => setIsPlain((p) => !p)}>No blur</Button>
        <Button testID="bf-fresh" onPress={() => instantly(() => { setAreFadersShown(true); setFaders((f) => f + 1); })}>Faders at once</Button>
      </Buttons>
      <Widths>
        <AnimatedNumber value={1204} locale="en-US" testID="aw-plain" />
        <Words testID="aw-plain-text">1,204</Words>
        <AnimatedNumber value={1204} format={{ kind: "number", prefix: "$" }} locale="en-US" testID="aw-prefix" />
        <Words testID="aw-prefix-text">$1,204</Words>
        <AnimatedNumber value={1204} locale="en-US" hasSteadyWidth testID="aw-steady" />
        <TabularWords testID="aw-steady-text">1,204</TabularWords>
      </Widths>
    </Page>
  );
};

render(<App />);
