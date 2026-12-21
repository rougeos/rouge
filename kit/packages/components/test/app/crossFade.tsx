// The blur cross-fade (test/cross_fade.py): texts that change in place, on white, each in a row
// between two words, so that a check can read where the layers and their neighbors are drawn in
// every frame. Layers are <id>-<n>, n counting the changes shown.
//   cf   the text, its box on a spring (the default), between cf-before and cf-after
//   ci   the same text, its box at once (resize instant), between ci-before and ci-after
//   cx   the same text, every change at once (interrupt)
//   cr   the same text, a change replacing a young arrival (replace; young: half the fade)
//   cy   the same, young for the whole fade
//   cl   the same text, live (a status)
//   ca-start, ca-center, ca-end   the same text in 320 point boxes (ca-start-box, …)
//   ce   an element, keyed: a 24 point square or a 48 by 32 card
//   cm   mounted by cm-show, after the app's first frame (in an animated batch)
// The texts are "Short" and "A much longer title" in turn. Buttons:
//   c-next the other text; c-flood 200 changes in one second (one every 5 ms); c-frames a change
//   every 16 ms for one second; c-many 500 changes, one every 2 ms; each stream ends on
//   "Last of the stream"; c-quick three changes 60 ms apart, inside one fade ("Quick one", "Quick
//   two, a longer one", "Quick three"), as presses on Next would make; c-element the other element; c-fresh draws everything again from
//   nothing (a fresh render, at once); cm-show mounts cm.
import { useState, type FC } from "react";
import { instantly, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CrossFade, Row } from "../../src/index.ts";

//
// Constants.
//

const TEXTS = ["Short", "A much longer title"] as const;

const LAST = "Last of the stream";

const QUICK = ["Quick one", "Quick two, a longer one", "Quick three"] as const;

//
// Props.
//

interface LineProps {
  readonly text: string;
  readonly resize?: "animated" | "instant";
  readonly whileChanging?: "wait" | "interrupt" | "replace";
  readonly youngMs?: number;
  readonly isLive?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
  p-6
  bg-white
  w-full
  h-full
`;

const Line = tiwi(Row)`
  items-center
  gap-2
  h-7
  text-lg
  text-primary
`;

const Words = tiwi.text`
  text-lg
  text-primary
`;

const Box = tiwi(Row)`
  items-center
  w-[320px]
  h-7
  text-lg
  text-primary
`;

const Square = tiwi.view`
  size-6
  bg-black
`;

const Card = tiwi.view`
  w-12
  h-8
  bg-black
`;

const Buttons = tiwi(Row)`
  flex-wrap
  gap-2
`;

//
// Component.
//

const TextLine: FC<LineProps> = props => {
  const { text, resize, whileChanging, youngMs, isLive, testID } = props;

  return (
    <Line>
      <Words testID={`${testID}-before`}>Title</Words>
      <CrossFade resize={resize} whileChanging={whileChanging} youngMs={youngMs} isLive={isLive} testID={testID}>{text}</CrossFade>
      <Words testID={`${testID}-after`}>end</Words>
    </Line>
  );
};

const App: FC = () => {
  const [text, setText] = useState<string>(TEXTS[0]);
  const [isCard, setIsCard] = useState(false);
  const [isLateShown, setIsLateShown] = useState(false);
  const [generation, setGeneration] = useState(0);
  // `count` changes, one every `every` ms, the last to LAST.
  const run = (count: number, every: number) => {
    Array.from({ length: count }, (_, i) => setTimeout(() => setText(i === count - 1 ? LAST : `Change ${i}`), every * (i + 1)));
  };

  return (
    <Page key={generation}>
      <TextLine text={text} testID="cf" />
      <TextLine text={text} resize="instant" testID="ci" />
      <TextLine text={text} whileChanging="interrupt" testID="cx" />
      <TextLine text={text} whileChanging="replace" testID="cr" />
      <TextLine text={text} whileChanging="replace" youngMs={250} testID="cy" />
      <TextLine text={text} isLive testID="cl" />
      {(["start", "center", "end"] as const).map((align) => (
        <Box key={align} testID={`ca-${align}-box`}>
          <CrossFade align={align} className="grow" testID={`ca-${align}`}>{text}</CrossFade>
        </Box>
      ))}
      <Line>
        <Words testID="ce-before">Item</Words>
        <CrossFade contentKey={isCard ? "card" : "square"} label={isCard ? "Card" : "Square"} testID="ce">
          {isCard ? <Card /> : <Square />}
        </CrossFade>
        <Words testID="ce-after">end</Words>
      </Line>
      {isLateShown ? <TextLine text={text} testID="cm" /> : undefined}
      <Buttons>
        <Button testID="c-next" onPress={() => setText((t) => (t === TEXTS[0] ? TEXTS[1] : TEXTS[0]))}>Next</Button>
        <Button testID="c-flood" onPress={() => run(200, 5)}>Flood</Button>
        <Button testID="c-frames" onPress={() => run(60, 16)}>Every frame</Button>
        <Button testID="c-many" onPress={() => run(500, 2)}>Many</Button>
        <Button testID="c-quick" onPress={() => QUICK.forEach((t, i) => setTimeout(() => setText(t), 60 * i))}>Quick</Button>
        <Button testID="c-element" onPress={() => setIsCard((c) => !c)}>Element</Button>
        <Button testID="c-fresh" onPress={() => instantly(() => setGeneration((g) => g + 1))}>Fresh</Button>
        <Button testID="cm-show" onPress={() => setIsLateShown(true)}>Show</Button>
      </Buttons>
    </Page>
  );
};

render(<App />);
