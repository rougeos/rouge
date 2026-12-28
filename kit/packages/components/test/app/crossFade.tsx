// The blur cross-fade (test/cross_fade.py): texts that change in place, on white, each in a row
// between two words, so that a check can read where the layers and their neighbors are drawn in
// every frame. Layers are <id>-<n>, n counting the changes shown.
//   cf   the text, its box on a spring (the default), between cf-before and cf-after
//   ci   the same text, its box at once (resize instant), between ci-before and ci-after
//   cl   the same text, live (a status)
//   ca-start, ca-center, ca-end   the same text in 320 point boxes (ca-start-box, …)
//   ck-center, ck-center-spring, ck-end, ck-end-spring   the same text, its box only as wide as it,
//        centered in a 320 point bar between two growing sides (ck-center-bar), as a window's
//        title, or at the end of one after a growing side (ck-end-bar): a change moves the box's
//        start edge (T545). The box at once, and on a spring. ck-seeded the centered one with no
//        align, the fault the check must see
//   ce   an element, keyed: a 24 point square or a 48 by 32 card
//   cm   mounted by cm-show, after the app's first frame (in an animated batch)
//   cc   the same text between cc-before and cc-after, in a row (cc-row) centered in a 320 point
//        box: the row is sized by its content and has no curve of its own (T532, today's jump)
//   ccs  the same, the row given the cross-fade's spring (`motion-resize`): the documented way
//   cw   the same text inside a plain box, between cw-before and cw-after: a box between the
//        cross-fade and its row, as the scroll fade around the now-playing title (T532)
//   cws  the same, the box between given the cross-fade's spring
//   ct   texts longer than its row, 200 points wide (ct-box), and then a short one, in turn (c-long;
//        T547); ct-ref the first of them in a plain text that shrinks and truncates, the same row;
//        ctb the same texts in the same row (ctb-box) with a fixed 24 point box after them
//        (ctb-tail), as a header's title and its button; ctx the same with the cross-fade's box
//        kept from shrinking (shrink-0, as before T547): the seeded fault the check must see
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

const LONGS = ["A title much too long for its row", "Another title, longer than the row as well", "Short"] as const;

const QUICK = ["Quick one", "Quick two, a longer one", "Quick three"] as const;

//
// Props.
//

interface BarProps {
  readonly text: string;
  readonly align?: "center" | "end";
  readonly isCentered: boolean;
  readonly resize: "animated" | "instant";
  readonly testID: string;
}

interface LineProps {
  readonly text: string;
  readonly resize?: "animated" | "instant";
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

// Beside the other rows, which fill the window's height.
const Bars = tiwi(Column)`
  absolute
  top-6
  right-6
  gap-5
`;

// What grows on each side of a bar's text.
const Side = tiwi.view`
  grow
`;

const Centered = tiwi(Column)`
  items-center
  w-[320px]
  h-7
`;

// The row and the box of `ccs` and `cws`: given the cross-fade's spring, as an author is told to.
const SpringLine = tiwi(Line)`
  motion-resize
`;

const Wrap = tiwi.view`
  flex
  flex-row
`;

const SpringWrap = tiwi(Wrap)`
  motion-resize
`;

const Narrow = tiwi(Row)`
  items-center
  w-[200px]
  h-7
  text-lg
  text-primary
  bg-white
`;

const Tail = tiwi.view`
  size-6
  shrink-0
  bg-black
`;

const Plain = tiwi.text`
  truncate-fade
  min-w-0
  shrink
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
  const { text, resize, isLive, testID } = props;

  return (
    <Line>
      <Words testID={`${testID}-before`}>Title</Words>
      <CrossFade resize={resize} isLive={isLive} testID={testID}>{text}</CrossFade>
      <Words testID={`${testID}-after`}>end</Words>
    </Line>
  );
};

const BarLine: FC<BarProps> = props => {
  const { text, align, isCentered, resize, testID } = props;

  return (
    <Box testID={`${testID}-bar`}>
      <Side />
      <CrossFade align={align} resize={resize} testID={testID}>{text}</CrossFade>
      {isCentered ? <Side /> : undefined}
    </Box>
  );
};

const App: FC = () => {
  const [text, setText] = useState<string>(TEXTS[0]);
  const [isCard, setIsCard] = useState(false);
  const [isLateShown, setIsLateShown] = useState(false);
  const [long, setLong] = useState(0);
  const [generation, setGeneration] = useState(0);
  // `count` changes, one every `every` ms, the last to LAST.
  const run = (count: number, every: number) => {
    Array.from({ length: count }, (_, i) => setTimeout(() => setText(i === count - 1 ? LAST : `Change ${i}`), every * (i + 1)));
  };

  return (
    <Page key={generation}>
      <TextLine text={text} testID="cf" />
      <TextLine text={text} resize="instant" testID="ci" />
      <TextLine text={text} isLive testID="cl" />
      {(["start", "center", "end"] as const).map((align) => (
        <Box key={align} testID={`ca-${align}-box`}>
          <CrossFade align={align} className="grow" testID={`ca-${align}`}>{text}</CrossFade>
        </Box>
      ))}
      <Centered>
        <Line testID="cc-row">
          <Words testID="cc-before">by</Words>
          <CrossFade testID="cc">{text}</CrossFade>
          <Words testID="cc-after">now</Words>
        </Line>
      </Centered>
      <Centered>
        <SpringLine testID="ccs-row">
          <Words testID="ccs-before">by</Words>
          <CrossFade testID="ccs">{text}</CrossFade>
          <Words testID="ccs-after">now</Words>
        </SpringLine>
      </Centered>
      <Line>
        <Words testID="cw-before">Title</Words>
        <Wrap>
          <CrossFade testID="cw">{text}</CrossFade>
        </Wrap>
        <Words testID="cw-after">end</Words>
      </Line>
      <Line>
        <Words testID="cws-before">Title</Words>
        <SpringWrap>
          <CrossFade testID="cws">{text}</CrossFade>
        </SpringWrap>
        <Words testID="cws-after">end</Words>
      </Line>
      <Narrow testID="ct-box">
        <CrossFade testID="ct">{LONGS[long]}</CrossFade>
      </Narrow>
      <Narrow testID="ctb-box">
        <CrossFade testID="ctb">{LONGS[long]}</CrossFade>
        <Tail testID="ctb-tail" />
      </Narrow>
      <Narrow testID="ctx-box">
        <CrossFade className="shrink-0" testID="ctx">{LONGS[long]}</CrossFade>
        <Tail testID="ctx-tail" />
      </Narrow>
      <Narrow testID="ct-ref">
        <Plain>{LONGS[0]}</Plain>
      </Narrow>
      <Line>
        <Words testID="ce-before">Item</Words>
        <CrossFade contentKey={isCard ? "card" : "square"} label={isCard ? "Card" : "Square"} testID="ce">
          {isCard ? <Card /> : <Square />}
        </CrossFade>
        <Words testID="ce-after">end</Words>
      </Line>
      {isLateShown ? <TextLine text={text} testID="cm" /> : undefined}
      <Buttons>
        <Button testID="c-long" onPress={() => setLong((n) => (n + 1) % LONGS.length)}>Long</Button>
        <Button testID="c-next" onPress={() => setText((t) => (t === TEXTS[0] ? TEXTS[1] : TEXTS[0]))}>Next</Button>
        <Button testID="c-flood" onPress={() => run(200, 5)}>Flood</Button>
        <Button testID="c-frames" onPress={() => run(60, 16)}>Every frame</Button>
        <Button testID="c-many" onPress={() => run(500, 2)}>Many</Button>
        <Button testID="c-quick" onPress={() => QUICK.forEach((t, i) => setTimeout(() => setText(t), 60 * i))}>Quick</Button>
        <Button testID="c-element" onPress={() => setIsCard((c) => !c)}>Element</Button>
        <Button testID="c-fresh" onPress={() => instantly(() => setGeneration((g) => g + 1))}>Fresh</Button>
        <Button testID="cm-show" onPress={() => setIsLateShown(true)}>Show</Button>
      </Buttons>
      <Bars>
        <BarLine text={text} align="center" isCentered resize="instant" testID="ck-center" />
        <BarLine text={text} align="center" isCentered resize="animated" testID="ck-center-spring" />
        <BarLine text={text} align="end" isCentered={false} resize="instant" testID="ck-end" />
        <BarLine text={text} align="end" isCentered={false} resize="animated" testID="ck-end-spring" />
        <BarLine text={text} isCentered resize="instant" testID="ck-seeded" />
      </Bars>
    </Page>
  );
};

render(<App />);
