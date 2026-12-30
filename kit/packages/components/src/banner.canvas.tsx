// Three designs of one banner inside an app's window, to choose between (T2784). A first round: a
// prototype over fake data, not the component. The controls over the window choose the design, what
// happened, how long the words are, the window's size, and whether the banner is there (to see it
// come and go).
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { panelLeft, squarePen, triangleAlert } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { IconButton } from "./iconButton.tsx";
import { List } from "./list.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl, type SegmentOption } from "./segmentedControl.tsx";
import { Switch } from "./switch.tsx";
import { Text } from "./text.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Types.
//

type Design = "A: Top" | "B: Floating" | "C: Bottom line";

type Change = "Not saved" | "Changed elsewhere";

type Words = "Short" | "Long";

type WindowSize = "Small" | "Wide";

//
// Constants.
//

const MESSAGES: Record<Change, Record<Words, string>> = {
  "Not saved": {
    Short: "Not saved. Your text is still here.",
    Long: "Your last change could not be saved. Your text is still here. Keep this window open until it is saved.",
  },
  "Changed elsewhere": {
    Short: "Changed elsewhere. Yours is still here.",
    Long: "This note was changed somewhere else while you were editing it. Your text is still here. Save a copy to keep both.",
  },
};

const ACTIONS: Record<Change, string> = {
  "Not saved": "Try Again",
  "Changed elsewhere": "Save a Copy",
};

const NOTES = [
  { id: "trip", title: "Trip to the coast", subtitle: "Leave early on Friday" },
  { id: "garden", title: "Garden", subtitle: "Order bulbs before the frost" },
  { id: "books", title: "Books to read", subtitle: "The two from the library" },
  { id: "dinner", title: "Dinner on Sunday", subtitle: "Ask who eats fish" },
];

const PARAGRAPHS = [
  "Leave early on Friday, before the road gets busy. The ferry goes at ten and again at two.",
  "Pack the blue bag: two sweaters, the rain jackets, walking shoes and the charger that stayed behind last time.",
  "The house has no coffee maker, so bring the small one. There is a shop in the village that closes at six.",
  "Saturday: walk to the lighthouse if it is dry. It takes an hour and a half each way, and the path is steep near the end.",
  "Sunday: breakfast late, then the market. Buy smoked fish and the good bread for the way home.",
  "Ask the neighbors to water the plants and take in the mail until Monday evening.",
  "The key is in the box by the back door. Turn the water off before leaving and close the shutters upstairs.",
  "Call the garage about the spare tire before Thursday.",
];

const DESIGNS: SegmentOption<Design>[] = [
  { value: "A: Top", label: "A: Top" },
  { value: "B: Floating", label: "B: Floating" },
  { value: "C: Bottom line", label: "C: Bottom line" },
];

const CHANGES: SegmentOption<Change>[] = [
  { value: "Not saved", label: "Not saved" },
  { value: "Changed elsewhere", label: "Changed elsewhere" },
];

const LENGTHS: SegmentOption<Words>[] = [
  { value: "Short", label: "Short" },
  { value: "Long", label: "Long" },
];

const SIZES: SegmentOption<WindowSize>[] = [
  { value: "Small", label: "Small" },
  { value: "Wide", label: "Wide" },
];

//
// Props.
//

interface BannerProps {
  readonly design: Design;
  readonly change: Change;
  readonly words: Words;
}

interface SampleWindowProps extends BannerProps {
  readonly windowSize: WindowSize;
  readonly isShown: boolean;
}

//
// Style.
//

// A: a strip across the content's top edge. It takes its own room, so nothing is covered.
const Strip = tiwi(Row)`
  shrink-0
  items-center
  gap-2
  ps-3
  pe-1.5
  py-1.5
  bg-fill-1
  border-b-[0.5px]
  border-line-1
  enter-standard-blur
  exit-standard-blur
`;

// B: a card over the content's lower edge, as wide as what it says. The text stays where it is.
const Float = tiwi(Column)`
  absolute
  start-0
  end-0
  bottom-0
  items-center
  p-3
  enter-standard-blur
  exit-standard-blur
`;

const Card = tiwi(Row)`
  max-w-full
  items-center
  gap-2
  ps-3
  pe-1.5
  py-1.5
  bg-surface-1
  dark:bg-surface-2
  ring-[0.5px]
  ring-line-2
  shadow-menu
  rounded-xl
  corner-continuous
`;

// C: a quiet line under the text, like the status line of a file window.
const Line = tiwi(Row)`
  shrink-0
  items-center
  gap-2
  ps-3
  pe-1
  py-1
  border-t-[0.5px]
  border-line-1
  enter-standard-blur
  exit-standard-blur
`;

const Sign = tiwi.view`
  shrink-0
  text-warning
`;

const Message = tiwi.text`
  min-w-0
  shrink
  text-sm
  text-primary
  whitespace-normal

  ${{
    fills: "flex-1",
    quiet: `
      text-xs
      text-secondary
    `,
  }}
`;

const Body = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Library = tiwi(Column)`
  w-1/4
  min-w-[180px]
  shrink-0
  min-h-0
`;

const Page = tiwi(Column)`
  relative
  flex-1
  min-h-0
`;

const Writing = tiwi.scroll`
  flex-1
  min-h-0
  motion-resize
`;

const Sheet = tiwi(Column)`
  gap-3
  px-5
  py-4
`;

const Title = tiwi.text`
  text-xl
  font-semibold
  text-primary-solid
`;

const Paragraph = tiwi.text`
  text-sm
  text-primary
  whitespace-normal
`;

const Board = tiwi(Column)`
  items-center
  gap-4
`;

const Controls = tiwi(Row)`
  items-center
  gap-2
`;

//
// Component.
//

const Banner: FC<BannerProps> = props => {
  const { design, change, words } = props;
  const message = MESSAGES[change][words];
  const action = ACTIONS[change];

  if (design === "B: Floating") {
    return (
      <Float role="none">
        <Card role="status" aria-label={message}>
          <Sign role="none">
            <Icon icon={triangleAlert} size={14} />
          </Sign>
          <Message>{message}</Message>
          <Button>{action}</Button>
        </Card>
      </Float>
    );
  }

  if (design === "C: Bottom line") {
    return (
      <Line role="status" aria-label={message}>
        <Sign role="none">
          <Icon icon={triangleAlert} size={12} />
        </Sign>
        <Message $fills $quiet>{message}</Message>
        <Button size="small">{action}</Button>
      </Line>
    );
  }

  return (
    <Strip role="status" aria-label={message}>
      <Sign role="none">
        <Icon icon={triangleAlert} size={14} />
      </Sign>
      <Message $fills>{message}</Message>
      <Button>{action}</Button>
    </Strip>
  );
};

const SampleWindow: FC<SampleWindowProps> = props => {
  const { design, change, words, windowSize, isShown } = props;
  const isWide = windowSize === "Wide";

  return (
    <WindowFrame
      title="Notes"
      layout="unified"
      width={isWide ? 860 : 600}
      height={isWide ? 550 : 390}
      toolbar={
        <Toolbar label="Notes">
          <IconButton label="Hide note list" icon={panelLeft} />
          <ToolbarTitle title="Notes" subtitle="4 notes on this device" />
          <ToolbarSpace />
          <Button variant="light" icon={squarePen}>New Note</Button>
        </Toolbar>
      }
    >
      <Body role="none">
        <Library role="none">
          <List label="Notes" items={NOTES} selected={["trip"]} look="accent" isInSidebar />
        </Library>
        <Page role="none">
          <WindowContent>
            {isShown && design === "A: Top" ? <Banner design={design} change={change} words={words} /> : undefined}
            <Writing>
              <Sheet role="none">
                <Title role="heading">Trip to the coast</Title>
                {PARAGRAPHS.map(paragraph => <Paragraph key={paragraph}>{paragraph}</Paragraph>)}
              </Sheet>
            </Writing>
            {isShown && design !== "A: Top" ? <Banner design={design} change={change} words={words} /> : undefined}
          </WindowContent>
        </Page>
      </Body>
    </WindowFrame>
  );
};

const Compare: FC = () => {
  const [design, setDesign] = useState<Design>("A: Top");
  const [change, setChange] = useState<Change>("Not saved");
  const [words, setWords] = useState<Words>("Short");
  const [windowSize, setWindowSize] = useState<WindowSize>("Small");
  const [isShown, setShown] = useState(true);

  return (
    <Board role="none">
      <Controls role="none">
        <SegmentedControl label="Design" options={DESIGNS} value={design} onChange={setDesign} />
        <SegmentedControl label="What happened" options={CHANGES} value={change} onChange={setChange} />
        <SegmentedControl label="Words" options={LENGTHS} value={words} onChange={setWords} />
        <SegmentedControl label="Window" options={SIZES} value={windowSize} onChange={setWindowSize} />
        <Text>Banner</Text>
        <Switch label="Banner" isChecked={isShown} onChange={setShown} />
      </Controls>
      <SampleWindow design={design} change={change} words={words} windowSize={windowSize} isShown={isShown} />
    </Board>
  );
};

export const BannerCompare = entry("Banner: compare", () => <Compare />, { group: "Components/Banner", size: [920, 660], center: true });
