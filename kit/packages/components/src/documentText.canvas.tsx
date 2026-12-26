// A document's title and text (documentTitle.tsx, documentText.tsx) in the window of an app like
// Notes: a list, the page beside it, and a warning that takes its own height below the text.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { circleAlert, squarePen } from "@rouge-kit/icons";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { DOCUMENT_TYPE, DocumentTypePreviewContext, type DocumentType } from "./document-type.ts";
import { DocumentText } from "./documentText.tsx";
import { DocumentTitle } from "./documentTitle.tsx";
import { Icon } from "./icon.tsx";
import { List } from "./list.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Text } from "./text.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Types.
//

interface Sample {
  readonly id: string;
  readonly title: string;
  readonly text: string;
}

type WindowSize = "regular" | "small";
type Line = "system" | "loose";

//
// Constants.
//

const GROUP = "Components/Document";
const WINDOW: Record<WindowSize, { readonly width: number; readonly height: number }> = {
  regular: { width: 860, height: 550 },
  small: { width: 600, height: 390 },
};

const TITLES = { "22": { size: 22, line: 26 }, "24": DOCUMENT_TYPE.title };
const TEXTS: Record<string, Record<Line, DocumentType["text"]>> = {
  "14": { system: { size: 14, line: 17 }, loose: { size: 14, line: 20 } },
  "15": { system: DOCUMENT_TYPE.text, loose: { size: 15, line: 22 } },
  "16": { system: { size: 16, line: 20 }, loose: { size: 16, line: 24 } },
};

const SAMPLES: readonly Sample[] = [
  {
    id: "coast",
    title: "Saturday by the sea",
    text: "Take the early train to the coast.\n\nWalk from the station to the lighthouse before lunch. At low tide, follow the beach back to the pier and stop at the small harbor on the way.\n\nBring\n• A tide chart\n• Two sandwiches\n• A sketchbook and pencil\n\nLast train home at 18:40.",
  },
  {
    id: "repairs",
    title: "Repair café",
    text: [
      "Bring the small toolbox and the blue tin of spare buttons. Leave the first table clear for visitors and put the kettle by the window.",
      "09:00   Set up the room\n• Open the curtains\n• Put a chair on each side of every table\n• Sort the spare parts into trays\n• Leave space for bikes at the back",
      "10:00   Doors open\nHand everyone a card with a number on it. Ask about the story behind each object and write it on the back.",
      "On the mending table\n• Needles and thread\n• Iron-on patches\n• Soft measuring tape\n• Fabric scissors",
      "13:00   Lunch in the garden\nBring a loaf of bread and a pot of soup. The bowls are on the shelf above the sink.",
      "15:30   Before closing\nMatch each object with its card. Photograph the repairs for the next poster and return the extra chairs.",
      "Remember to water the fern on the windowsill.",
    ].join("\n\n"),
  },
  { id: "dressing", title: "Lemon dressing", text: "One lemon, olive oil, a spoonful of mustard." },
  {
    id: "long",
    title: "A title that is longer than the page is wide, to see how the end of it is reached while it is edited",
    text: "The title is one line. It scrolls sideways with the caret.",
  },
  { id: "empty", title: "", text: "" },
];

//
// Props.
//

interface NotebookProps {
  /** The sample open at first. */
  readonly initialId: string;
  readonly size: WindowSize;
  readonly hasWarning?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Room = tiwi(Column)`
  gap-4
`;

const Choices = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

const Layout = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Library = tiwi(Column)`
  w-[200px]
  shrink-0
  h-full
  px-2
`;

const Warning = tiwi(Row)`
  shrink-0
  items-center
  gap-3
  mx-4
  mt-2
  mb-4
  p-3
  bg-notice-fill
  border
  border-notice-line
  rounded-lg
  corner-continuous
  text-warning
`;

const Message = tiwi(Text)`
  flex-1
  text-primary-solid
`;

//
// Component.
//

const Notebook: FC<NotebookProps> = props => {
  const { initialId, size, hasWarning, testID } = props;
  const [notes, setNotes] = useState(SAMPLES);
  const [openId, setOpenId] = useState(initialId);
  const [createdId, setCreatedId] = useState<string>();
  const title = useRef<HostNode>(null);
  const text = useRef<HostNode>(null);
  const open = notes.find(note => note.id === openId);

  // Once for each note made here: going back to it in the list leaves the focus in the list.
  useLayoutEffect(() => {
    if (createdId && title.current) {
      native.focus(title.current);
    }
  }, [createdId]);

  const change = (edit: Partial<Sample>) => setNotes(all => all.map(note => note.id === openId ? { ...note, ...edit } : note));
  const create = () => {
    const id = `new-${notes.length}`;
    setNotes([{ id, title: "", text: "" }, ...notes]);
    setOpenId(id);
    setCreatedId(id);
  };

  return (
    <WindowFrame
      title="Notes"
      layout="unified"
      width={WINDOW[size].width}
      height={WINDOW[size].height}
      testID={testID}
      toolbar={
        <Toolbar label="Notes">
          <ToolbarTitle title="Notes" />
          <ToolbarSpace />
          <Button variant="light" icon={squarePen} testID={`${testID}-new`} onPress={create}>New Note</Button>
        </Toolbar>
      }
    >
      <Layout role="none">
        <Library role="none">
          <List
            label="Notes"
            items={notes.map(note => ({ id: note.id, title: note.title || "Untitled", subtitle: note.text.replace(/\s+/g, " ") || "No additional text" }))}
            rowHeight={46}
            selected={[openId]}
            reveal={openId}
            look="accent"
            isInSidebar
            testID={`${testID}-list`}
            onSelectionChange={ids => setOpenId(ids[0] ?? openId)}
          />
        </Library>
        <WindowContent key={openId} testID={`${testID}-page`}>
          <DocumentTitle
            label="Note title"
            value={open?.title ?? ""}
            placeholder="Title"
            testID={`${testID}-title`}
            ref={title}
            onChange={value => change({ title: value })}
            onSubmit={() => text.current && native.focus(text.current)}
          />
          <DocumentText
            label="Note text"
            value={open?.text ?? ""}
            placeholder="Start writing…"
            testID={`${testID}-text`}
            ref={text}
            onChange={value => change({ text: value })}
          />
          {hasWarning ? (
            <Warning role="status" testID={`${testID}-notice`}>
              <Icon icon={circleAlert} size={18} />
              <Message>Couldn’t save. Keep Notes open.</Message>
              <Button variant="primary" size="large">Retry</Button>
            </Warning>
          ) : undefined}
        </WindowContent>
      </Layout>
    </WindowFrame>
  );
};

const Round: FC = () => {
  const [title, setTitle] = useState<keyof typeof TITLES>("24");
  const [text, setText] = useState("15");
  const [line, setLine] = useState<Line>("system");
  const [size, setSize] = useState<WindowSize>("regular");
  const [warning, setWarning] = useState("none");

  return (
    <Room>
      <Choices>
        <SegmentedControl label="Title size" options={[{ value: "22", label: "Title 22" }, { value: "24", label: "24" }]} value={title} testID="document-title-size" onChange={setTitle} />
        <SegmentedControl label="Text size" options={[{ value: "14", label: "Text 14" }, { value: "15", label: "15" }, { value: "16", label: "16" }]} value={text} testID="document-text-size" onChange={setText} />
        <SegmentedControl label="Line height" options={[{ value: "system", label: "macOS Line" }, { value: "loose", label: "Looser" }]} value={line} testID="document-line" onChange={setLine} />
        <SegmentedControl label="Window" options={[{ value: "regular", label: "Window 860 × 550" }, { value: "small", label: "600 × 390" }]} value={size} testID="document-window" onChange={setSize} />
        <SegmentedControl label="Warning" options={[{ value: "none", label: "Saved" }, { value: "shown", label: "Not Saved" }]} value={warning} testID="document-warning" onChange={setWarning} />
      </Choices>
      <DocumentTypePreviewContext.Provider value={{ title: TITLES[title], text: TEXTS[text]![line] }}>
        <Notebook initialId="coast" size={size} hasWarning={warning === "shown"} testID="document" />
      </DocumentTypePreviewContext.Provider>
    </Room>
  );
};

//
// Entries.
//

export const Choose = entry("Document title and text (compare)", () => <Round />, { group: GROUP, size: [908, 660], padding: 24, background: "sunken" });

export const Long = entry("Long text", () => <Notebook initialId="repairs" size="regular" testID="document-long" />, { group: GROUP, size: "content", background: "sunken" });

export const Empty = entry("Empty", () => <Notebook initialId="empty" size="regular" testID="document-empty" />, { group: GROUP, size: "content", background: "sunken" });

export const LongTitle = entry("Long title", () => <Notebook initialId="long" size="small" testID="document-long-title" />, { group: GROUP, size: "content", background: "sunken" });

export const Small = entry("Small window with a warning", () => (
  <Notebook initialId="repairs" size="small" hasWarning testID="document-small" />
), { group: GROUP, size: "content", background: "sunken" });
