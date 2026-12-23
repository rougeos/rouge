// How motion counts its time when the drawing stands still (test/stall.py, T442). Every square
// fades in and out in a straight line over one second, so its opacity is the time its motion has
// counted, in seconds.
//   st-long     fades in over three seconds, from the page's first frame shown by st-start
//   st-<n>      the square of the pair: st-swap removes the one there and adds the next, in one
//               change; st-stagger removes it in one change and adds the next in another, 40 ms later
//   st-twice    the swap, and a second swap 120 ms after it
//   sn          an animated number; sn-inc adds one, sn-twice adds one and, 60 ms later, another
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AnimatedNumber, Button, Column, Row } from "../../src/index.ts";

//
// Constants.
//

const SECOND_SWAP_MS = 120;

const SECOND_ADD_MS = 60;

const STAGGER_MS = 40;

//
// Style.
//

const Page = tiwi(Column)`
  gap-8
  p-6
  bg-white
  w-full
  h-full
`;

const Place = tiwi.view`
  size-16
`;

const Long = tiwi.view`
  size-16
  bg-black
  enter-fade
  duration-3000
  ease-linear
`;

const Square = tiwi.view`
  absolute
  left-0
  top-0
  size-16
  bg-black
  enter-fade
  exit-fade
  duration-1000
  ease-linear
`;

//
// Component.
//

const App: FC = () => {
  const [isStarted, setIsStarted] = useState(false);
  const [square, setSquare] = useState<number | undefined>(0);
  const [value, setValue] = useState(1234);
  const swap = () => setSquare((n) => (n ?? 0) + 1);

  return (
    <Page>
      <Place>{isStarted && <Long testID="st-long" />}</Place>
      <Place>{square !== undefined && <Square key={square} testID={`st-${square}`} />}</Place>
      <AnimatedNumber value={value} size="xl" testID="sn" />
      <Row>
        <Button testID="st-start" onPress={() => setIsStarted((s) => !s)}>Start</Button>
        <Button testID="st-swap" onPress={swap}>Swap</Button>
        <Button testID="st-twice" onPress={() => { swap(); setTimeout(swap, SECOND_SWAP_MS); }}>Twice</Button>
        <Button testID="st-stagger" onPress={() => { const next = (square ?? 0) + 1; setSquare(undefined); setTimeout(() => setSquare(next), STAGGER_MS); }}>Stagger</Button>
        <Button testID="sn-inc" onPress={() => setValue((v) => v + 1)}>One</Button>
        <Button testID="sn-twice" onPress={() => { setValue((v) => v + 1); setTimeout(() => setValue((v) => v + 1), SECOND_ADD_MS); }}>Two</Button>
      </Row>
    </Page>
  );
};

render(<App />);
