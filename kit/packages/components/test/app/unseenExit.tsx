// What was not seen before it was removed (test/unseen_exit.py, T442).
//   ue-number   an animated number; ue-twice adds one and, 60 ms later, another, so that the last
//               digit is replaced twice
//   ue-<look>-<n>  a square in a place of its own, with an exit of a second: ue-swap-<look> removes
//               it, or adds the next where there is none, and ue-early adds one and removes it 30 ms
//               later
//     seen      a plain one: its exit is drawn
//     clear     with no opacity of its own
//     inside    in a box with no opacity
//     early     entering with no ink for the first third of its way, as a rolling digit does
//     rest      a plain one: ue-rest removes it, and lets the page come to rest 100 ms later (`atRest`, T2506)
import { useState, type FC } from "react";
import { atRest, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AnimatedNumber, Button, Column, Row } from "../../src/index.ts";

//
// Constants.
//

const SECOND_ADD_MS = 60;

const EARLY_MS = 30;

const REST_MS = 100;

const LOOKS = ["seen", "clear", "inside", "early", "rest"] as const;

type Look = (typeof LOOKS)[number];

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
  ${{ clear: `opacity-0` }}
`;

const Square = tiwi.view`
  size-16
  bg-black
  exit-fade
  duration-1000
  ease-linear
  ${{
    look: {
      seen: ``,
      clear: `opacity-0`,
      inside: ``,
      early: `enter-roll-up`,
      rest: ``,
    },
  }}
`;

//
// Component.
//

const App: FC = () => {
  const [value, setValue] = useState(1234);
  const [shown, setShown] = useState<Record<Look, number>>({ seen: 0, clear: 0, inside: 0, early: 0, rest: 0 });
  // An even count has no square: count n is square n / 2 once it is odd.
  const next = (look: Look) => setShown((s) => ({ ...s, [look]: s[look] + 1 }));

  return (
    <Page>
      <AnimatedNumber value={value} size="xl" testID="ue-number" />
      <Row>
        {LOOKS.map((look) => (
          <Place key={look} $clear={look === "inside"}>
            {shown[look] % 2 === 1 && <Square key={shown[look]} $look={look} testID={`ue-${look}-${(shown[look] - 1) / 2}`} />}
          </Place>
        ))}
      </Row>
      <Row>
        <Button testID="ue-twice" onPress={() => { setValue((v) => v + 1); setTimeout(() => setValue((v) => v + 1), SECOND_ADD_MS); }}>Twice</Button>
        {LOOKS.map((look) => (
          <Button key={look} testID={`ue-swap-${look}`} onPress={() => next(look)}>{look}</Button>
        ))}
        <Button testID="ue-early" onPress={() => { next("early"); setTimeout(() => next("early"), EARLY_MS); }}>Early</Button>
        <Button testID="ue-rest" onPress={() => { next("rest"); setTimeout(() => atRest(() => undefined), REST_MS); }}>Rest</Button>
      </Row>
    </Page>
  );
};

render(<App />);
