// Where an element that leaves is drawn while it fades (test/leaving_place.py, T338): small boxes in
// the middle of a wider one, each of which loses what `lp-<case>-gone` names on a press of
// `lp-<case>-go`. `lp-<case>-stays` is what stays beside it, so a check can see that the box moved.
//   row     a row as wide as its content, centered: it loses its second child
//   only    the same with nothing else in it (the line under the lock screen's field)
//   nested  a row in a row, both as wide as their content: both move
//   tall    a column as tall as its content, centered in height: it loses its second line
//   again   the row, its other child getting longer 100 ms into the fade: it moves a second time
//   card    a card of a fixed size with a badge that leaves as a line above the card gets taller:
//           the card moves whole, and the badge is part of it
//   pushed  a column that loses its second line and gets a taller one, as a line above it gets
//           taller too: it takes a new size and moves, and is only pushed
//   spring  the row on a spring of its own (`motion-resize`)
//   ride    the row in a place that is on a spring, and a change of something else 100 ms into the
//           fade, while the row is on its way
//   box     a CrossFade that takes its new size at once, centered; its layers are lp-box-<n>
//   line    the same between two words, in a centered row
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CrossFade, Row } from "../../src/index.ts";

//
// Constants.
//

const CASES = ["row", "only", "nested", "tall", "again", "card", "pushed", "spring", "ride", "box", "line"] as const;

type Case = (typeof CASES)[number];

const SHORT = "Short";

const LONG = "A much longer title";

//
// Props.
//

interface NoteProps {
  readonly isGone: boolean;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  p-6
  bg-white
  w-full
  h-full
`;

const Middle = tiwi(Column)`
  items-center
  justify-center
  w-[400px]
  h-16
`;

const Pair = tiwi(Row)`
  gap-3
`;

const Top = tiwi(Column)`
  items-start
  w-[400px]
  h-16
`;

const SpringMiddle = tiwi(Middle)`
  motion-resize
`;

const Line = tiwi(Row)`
  items-center
  gap-2
  h-6
`;

const SpringLine = tiwi(Line)`
  motion-resize
`;

const Lines = tiwi(Column)`
  gap-1
`;

const Words = tiwi.text`
  text-lg
  text-primary
`;

const Leaving = tiwi.text`
  text-lg
  text-primary
  exit-fade
  duration-300
  ease-out
`;

const Spacer = tiwi.view`
  w-4
  h-2

  ${{
    tall: `h-6`,
    taller: `h-12`,
  }}
`;

const Card = tiwi(Row)`
  items-center
  gap-2
  w-[200px]
  h-6
  bg-black/10
`;

const Buttons = tiwi(Row)`
  gap-1
`;

//
// Component.
//

const Note: FC<NoteProps> = props => {
  const { isGone, testID } = props;
  return isGone ? undefined : <Leaving testID={testID}>Signed in</Leaving>;
};

const App: FC = () => {
  const [gone, setGone] = useState<ReadonlySet<Case>>(new Set());
  const [isLonger, setIsLonger] = useState(false);
  const [isRidden, setIsRidden] = useState(false);
  const isGone = (name: Case) => gone.has(name);

  const go = (name: Case) => {
    setGone((g) => new Set(g).add(name));
    if (name === "again") {
      setTimeout(() => setIsLonger(true), 100);
    }
    if (name === "ride") {
      setTimeout(() => setIsRidden(true), 100);
    }
  };

  return (
    <Page>
      <Middle>
        <Line testID="lp-row">
          <Words testID="lp-row-stays">Stays</Words>
          <Note isGone={isGone("row")} testID="lp-row-gone" />
        </Line>
      </Middle>
      <Middle>
        <Line testID="lp-only">
          <Note isGone={isGone("only")} testID="lp-only-gone" />
        </Line>
      </Middle>
      <Middle>
        <Line>
          <Words testID="lp-nested-stays">Stays</Words>
          <Line testID="lp-nested">
            <Words>Inner</Words>
            <Note isGone={isGone("nested")} testID="lp-nested-gone" />
          </Line>
        </Line>
      </Middle>
      <Middle>
        <Lines testID="lp-tall">
          <Words testID="lp-tall-stays">Stays</Words>
          <Note isGone={isGone("tall")} testID="lp-tall-gone" />
        </Lines>
      </Middle>
      <Middle>
        <Line testID="lp-again">
          <Words testID="lp-again-stays">{isLonger ? LONG : SHORT}</Words>
          <Note isGone={isGone("again")} testID="lp-again-gone" />
        </Line>
      </Middle>
      <Pair>
        <Middle>
          <Spacer $tall={isGone("card")} />
          <Card testID="lp-card">
            <Words testID="lp-card-stays">Stays</Words>
            <Note isGone={isGone("card")} testID="lp-card-gone" />
          </Card>
        </Middle>
        <Top>
          <Spacer $tall={isGone("pushed")} />
          <Lines testID="lp-pushed">
            <Words testID="lp-pushed-stays">Stays</Words>
            <Note isGone={isGone("pushed")} testID="lp-pushed-gone" />
            {isGone("pushed") ? <Spacer $taller /> : undefined}
          </Lines>
        </Top>
      </Pair>
      <Pair>
        <Middle>
          <SpringLine testID="lp-spring">
            <Words testID="lp-spring-stays">Stays</Words>
            <Note isGone={isGone("spring")} testID="lp-spring-gone" />
          </SpringLine>
        </Middle>
        <SpringMiddle>
          <Line testID="lp-ride">
            <Words testID="lp-ride-stays">Stays</Words>
            <Note isGone={isGone("ride")} testID="lp-ride-gone" />
          </Line>
        </SpringMiddle>
      </Pair>
      <Middle>
        <CrossFade resize="instant" testID="lp-box">{isGone("box") ? LONG : SHORT}</CrossFade>
      </Middle>
      <Middle>
        <Line testID="lp-line-row">
          <Words testID="lp-line-stays">by</Words>
          <CrossFade resize="instant" testID="lp-line">{isGone("line") ? LONG : SHORT}</CrossFade>
          <Words>now</Words>
        </Line>
      </Middle>
      <Buttons>
        {CASES.map((name) => (
          <Button key={name} testID={`lp-${name}-go`} onPress={() => go(name)}>{name}</Button>
        ))}
        <Words testID="lp-ridden">{isRidden ? "Changed" : "As it was"}</Words>
      </Buttons>
    </Page>
  );
};

render(<App />);
