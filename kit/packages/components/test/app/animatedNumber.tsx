// The animated number (test/animated_number.py): two numbers on one value, on white, each in a
// row between two texts, so that a check can read where the digits and their neighbors are drawn
// in every frame.
//   an        proportional figures, between an-before ("Total") and an-after ("items")
//   as        steady width (tabular figures), between as-before and as-after
//   am        mounted by am-show, after the app's first frame (in an animated batch)
// Their digits are an-<place>-<digit> (as-…, am-…), their signs and units an-prefix and
// an-suffix. Buttons:
//   b-inc +1, b-dec -1, b-jump +1000, b-nine sets 9, b-thousand sets 1234;
//   b-burst 200 changes in one second (one every 5 ms), to scattered values, ending on 1234;
//   b-frames a count by one every 16 ms for one second (1175 to 1234);
//   b-fresh draws both again from nothing at their value (a fresh render, at once);
//   am-show mounts the third number.
import { useState, type FC } from "react";
import { instantly, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AnimatedNumber, Button, Column, Row } from "../../src/index.ts";

//
// Props.
//

interface NumberLineProps {
  readonly value: number;
  readonly hasSteadyWidth?: boolean;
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

// Apart by more than the check's margin above and below a line (animated_number.py).
const Numbers = tiwi(Column)`
  gap-6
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

const Buttons = tiwi(Row)`
  flex-wrap
  gap-2
`;

//
// Component.
//

const NumberLine: FC<NumberLineProps> = props => {
  const { value, hasSteadyWidth, testID } = props;

  return (
    <Line>
      <Words testID={`${testID}-before`}>Total</Words>
      <AnimatedNumber value={value} hasSteadyWidth={hasSteadyWidth} testID={testID} />
      <Words testID={`${testID}-after`}>items</Words>
    </Line>
  );
};

const App: FC = () => {
  const [value, setValue] = useState(9);
  const [generation, setGeneration] = useState(0);
  const [isThirdShown, setIsThirdShown] = useState(false);
  // `count` changes, one every `every` ms, each to `at(i)`, the last to 1234.
  const run = (count: number, every: number, at: (i: number) => number) => {
    Array.from({ length: count }, (_, i) => setTimeout(() => setValue(i === count - 1 ? 1234 : at(i)), every * (i + 1)));
  };

  return (
    <Page>
      <Numbers key={generation}>
        <NumberLine value={value} testID="an" />
        <NumberLine value={value} hasSteadyWidth testID="as" />
      </Numbers>
      {isThirdShown ? <NumberLine value={value} testID="am" /> : undefined}
      <Buttons>
        <Button testID="b-inc" onPress={() => setValue((v) => v + 1)}>+1</Button>
        <Button testID="b-dec" onPress={() => setValue((v) => v - 1)}>−1</Button>
        <Button testID="b-jump" onPress={() => setValue((v) => v + 1000)}>+1000</Button>
        <Button testID="b-nine" onPress={() => setValue(9)}>9</Button>
        <Button testID="b-thousand" onPress={() => setValue(1234)}>1234</Button>
        <Button testID="b-burst" onPress={() => run(200, 5, (i) => 1000 + ((i * 7919) % 9000))}>Burst</Button>
        <Button testID="b-frames" onPress={() => run(60, 16, (i) => 1175 + i)}>Every frame</Button>
        <Button testID="b-fresh" onPress={() => instantly(() => setGeneration((g) => g + 1))}>Fresh</Button>
        <Button testID="am-show" onPress={() => setIsThirdShown(true)}>Show</Button>
      </Buttons>
    </Page>
  );
};

render(<App />);
