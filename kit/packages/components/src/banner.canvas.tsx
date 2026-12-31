// The banner inside an app's window (T2784, the design round's second turn): design B, floating at
// the bottom, as the component. All that changes it is inside the entry, since the focused canvas
// shows no knobs. Over it, a real window with a 412 pt pane whose content scrolls under the banner;
// under it, the two cases still, short and long, in panes of that width, light and dark, with the two
// readings of "brighter in light" side by side.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { panelLeft, squarePen } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { useBannerRoom } from "./banner-context.ts";
import { Banner, BannerScroll } from "./banner.tsx";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { IconButton } from "./iconButton.tsx";
import { List } from "./list.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl, type SegmentOption } from "./segmentedControl.tsx";
import { Switch } from "./switch.tsx";
import { Table, type TableColumn } from "./table.tsx";
import { Text } from "./text.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Types.
//

type Change = "Not saved" | "Changed elsewhere";

type Words = "Short" | "Long";

type Content = "Page" | "List" | "Editor";

type Colour = "Icon" | "Icon and ground";

//
// Constants.
//

const MESSAGES: Record<Change, Record<Words, string>> = {
  "Not saved": {
    Short: "Not saved. Your text is still here.",
    Long: "Your last change could not be saved. Your text is still here. Keep this window open until it is saved.",
  },
  "Changed elsewhere": {
    Short: "Changed elsewhere. Your text is kept.",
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
  "This is the last line of the note.",
];

const ITEMS = Array.from({ length: 16 }, (_, i) => ({
  id: `item-${i + 1}`,
  title: i === 15 ? "The last row of the list" : `Thing to pack ${i + 1}`,
}));

const CHANGES: SegmentOption<Change>[] = [
  { value: "Not saved", label: "Not saved" },
  { value: "Changed elsewhere", label: "Changed elsewhere" },
];

const LENGTHS: SegmentOption<Words>[] = [
  { value: "Short", label: "Short" },
  { value: "Long", label: "Long" },
];

const CONTENTS: SegmentOption<Content>[] = [
  { value: "Page", label: "Page" },
  { value: "List", label: "List" },
  { value: "Editor", label: "Editor" },
];

const COLOURS: SegmentOption<Colour>[] = [
  { value: "Icon", label: "A: brighter icon" },
  { value: "Icon and ground", label: "B: warm ground too" },
];

interface Running {
  readonly id: string;
  readonly name: string;
  readonly cpu: string;
  readonly memory: string;
}

const NAMES = ["Files", "Notes", "Settings", "Preview", "App Store", "Terminal"];

const RUNNING: readonly Running[] = Array.from({ length: 30 }, (_, i) => ({
  id: `app-${i}`,
  name: i === 29 ? "The last app of the table" : `${NAMES[i % NAMES.length]} ${i + 1}`,
  cpu: `${((i * 7) % 30) / 10} %`,
  memory: `${40 + ((i * 37) % 400)} MB`,
}));

const RUNNING_COLUMNS: readonly TableColumn<Running>[] = [
  { id: "name", title: "App", value: app => app.name, flex: 1 },
  { id: "cpu", title: "CPU", value: app => app.cpu, width: 80, isNumeric: true },
  { id: "memory", title: "Memory", value: app => app.memory, width: 90, isNumeric: true },
];

//
// Props.
//

interface MonitorProps {
  readonly appearance: "light" | "dark";
}

interface SampleWindowProps {
  readonly content: Content;
  readonly message: string | undefined;
  readonly actionLabel: string;
  readonly isTinted: boolean;
  readonly onAction: () => void;
}

interface StillProps {
  readonly caption: string;
  readonly testID: string;
  readonly change: Change;
  readonly words: Words;
  readonly appearance: "light" | "dark";
  readonly isTinted?: boolean;
}

//
// Style.
//

const Body = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Library = tiwi(Column)`
  w-[180px]
  shrink-0
  min-h-0
`;

const Page = tiwi(Column)`
  flex-1
  min-h-0
`;

const Writing = tiwi(BannerScroll)`
  flex-1
`;

// What a note's editor is (the document editor of Notes): one text field that fills its pane.
const Field = tiwi.input`
  w-full
  min-w-0
  min-h-full
  max-h-full
  px-6
  pt-5
  pb-6
  text-sm
  text-primary-solid
  outline-none
  selection:bg-selection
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
  gap-4
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const Pair = tiwi(Row)`
  gap-4
`;

const Stills = tiwi(Column)`
  gap-1
`;

const Pane = tiwi(Column)`
  w-[412px]
  h-[150px]
  overflow-hidden
  bg-window-content
  ring-[0.5px]
  ring-line-1
  rounded-window-card
  corner-continuous
`;

const Shade = tiwi(Column)`
  p-3
  bg-surface-1
`;

const Lines = tiwi(Column)`
  gap-1
  px-5
  py-3
`;

//
// Component.
//

const Editor: FC = () => {
  const room = useBannerRoom();
  const [text, setText] = useState(PARAGRAPHS.join("\n\n"));

  return (
    <Page role="none">
      <Field multiline role="textbox" aria-label="Note" testID="editor" value={text} endRoom={room?.room} endRoomNext={room?.next} onChangeText={setText} />
    </Page>
  );
};

const SampleWindow: FC<SampleWindowProps> = props => {
  const { content, message, actionLabel, isTinted, onAction } = props;
  let body: ReactNode;

  if (content === "Page") {
    body = (
      <Writing testID="page">
        <Sheet role="none">
          <Title role="heading">Trip to the coast</Title>
          {PARAGRAPHS.map(paragraph => <Paragraph key={paragraph}>{paragraph}</Paragraph>)}
        </Sheet>
      </Writing>
    );
  } else if (content === "List") {
    body = <List label="Things to pack" items={ITEMS} testID="things" />;
  } else {
    body = <Editor />;
  }

  return (
    <WindowFrame
      title="Notes"
      layout="unified"
      width={600}
      height={360}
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
          <WindowContent testID="pane">
            <Banner message={message} actionLabel={actionLabel} isTinted={isTinted} testID="banner" onAction={onAction}>
              {body}
            </Banner>
          </WindowContent>
        </Page>
      </Body>
    </WindowFrame>
  );
};

const Still: FC<StillProps> = props => {
  const { caption, testID, change, words, appearance, isTinted } = props;

  return (
    <Stills role="none">
      <Text $tone="secondary">{caption}</Text>
      <Pane role="none" appearance={appearance}>
        <Banner message={MESSAGES[change][words]} actionLabel={ACTIONS[change]} isTinted={isTinted} testID={testID} onAction={() => {}}>
          <Lines role="none" testID={`${testID}-behind`}>
            {PARAGRAPHS.slice(0, 5).map(paragraph => <Paragraph key={paragraph}>{paragraph}</Paragraph>)}
          </Lines>
        </Banner>
      </Pane>
    </Stills>
  );
};

// A table as Task Manager's, at its end: the last row stands above the banner, the header stays.
const Monitor: FC<MonitorProps> = props => {
  const { appearance } = props;
  const [isShown, setShown] = useState(true);

  return (
    <Shade role="none" appearance={appearance}>
      <WindowFrame title="Task Manager" layout="unified" width={460} height={320} toolbar={<Toolbar label="Task Manager"><ToolbarTitle title="Task Manager" /></Toolbar>}>
        <WindowContent isAlone testID={`monitor-${appearance}`}>
          <Banner message={isShown ? "Photos could not be quit. It is still running." : undefined} actionLabel="Dismiss" testID={`monitor-${appearance}-banner`} onAction={() => setShown(false)}>
            <Table label="Running apps" rows={RUNNING} rowKey={app => app.id} columns={RUNNING_COLUMNS} selected={["app-29"]} reveal="app-29" testID={`monitor-${appearance}-table`} />
          </Banner>
        </WindowContent>
      </WindowFrame>
    </Shade>
  );
};

const Floating: FC = () => {
  const [content, setContent] = useState<Content>("Page");
  const [change, setChange] = useState<Change>("Not saved");
  const [words, setWords] = useState<Words>("Short");
  const [colour, setColour] = useState<Colour>("Icon");
  const [isShown, setShown] = useState(true);

  return (
    <Board role="none">
      <Controls role="none">
        <Control role="none">
          <Text>Banner</Text>
          <Switch label="Banner" isChecked={isShown} onChange={setShown} />
        </Control>
        <SegmentedControl label="What happened" options={CHANGES} value={change} onChange={setChange} />
        <SegmentedControl label="Words" options={LENGTHS} value={words} onChange={setWords} />
      </Controls>
      <Controls role="none">
        <SegmentedControl label="Content" options={CONTENTS} value={content} onChange={setContent} />
        <SegmentedControl label="Colour in light" options={COLOURS} value={colour} onChange={setColour} />
      </Controls>
      <SampleWindow
        content={content}
        message={isShown ? MESSAGES[change][words] : undefined}
        actionLabel={ACTIONS[change]}
        isTinted={colour === "Icon and ground"}
        onAction={() => setShown(false)}
      />
      <Pair role="none">
        <Still caption="A: brighter icon (light)" testID="a-short" change="Not saved" words="Short" appearance="light" />
        <Still caption="B: warm ground too (light)" testID="b-short" change="Not saved" words="Short" appearance="light" isTinted />
      </Pair>
      <Pair role="none">
        <Still caption="A: long words (light)" testID="a-long" change="Changed elsewhere" words="Long" appearance="light" />
        <Still caption="B: long words (light)" testID="b-long" change="Changed elsewhere" words="Long" appearance="light" isTinted />
      </Pair>
      <Pair role="none">
        <Still caption="Dark, short" testID="dark-short" change="Changed elsewhere" words="Short" appearance="dark" />
        <Still caption="Dark, long" testID="dark-long" change="Not saved" words="Long" appearance="dark" />
      </Pair>
    </Board>
  );
};

export const BannerFloating = entry("Banner: floating", () => <Floating />, { group: "Components/Banner", size: [880, 1080], center: true });

export const BannerOverATable = entry("Banner: over a table", () => (
  <Pair role="none">
    <Monitor appearance="light" />
    <Monitor appearance="dark" />
  </Pair>
), { group: "Components/Banner", size: [1000, 380], center: true });
