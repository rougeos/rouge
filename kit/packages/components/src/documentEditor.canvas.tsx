// The document editor (documentEditor.tsx) in the window of an app like Notes: a list of notes, the
// note beside it, and the toolbar's buttons for a new note and for tasks. The list, the search and
// the window are the app's own, drawn here for the whole.
import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { listTodo, squarePen } from "@rouge-kit/icons";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { DocumentEditor, type DocumentPlace } from "./documentEditor.tsx";
import { IconButton } from "./iconButton.tsx";
import { List } from "./list.tsx";
import { readDocument } from "./readDocument.ts";
import { Row } from "./row.tsx";
import { SearchField } from "./searchField.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Types.
//

interface Note {
  readonly id: string;
  readonly text: string;
  readonly time: string;
}

type WindowSize = "regular" | "small";

//
// Constants.
//

const GROUP = "Components/Document";
const WINDOW: Record<WindowSize, { readonly width: number; readonly height: number }> = {
  regular: { width: 860, height: 550 },
  small: { width: 600, height: 390 },
};

const NOTES: readonly Note[] = [
  {
    id: "coast",
    time: "9:41",
    text: [
      "Saturday by the sea",
      "Take the early train to the coast.",
      "",
      "Walk from the station to the lighthouse before lunch. At low tide, follow the beach back to the pier and stop at the small harbor on the way.",
      "",
      "Bring",
      "- [x] A tide chart",
      "- [ ] Two sandwiches",
      "- [ ] A sketchbook and pencil",
      "",
      "Last train home at 18:40.",
    ].join("\n"),
  },
  {
    id: "repairs",
    time: "Yesterday",
    text: [
      "Repair café",
      "Bring the small toolbox and the blue tin of spare buttons. Leave the first table clear for visitors and put the kettle by the window.",
      "",
      "Before the doors open",
      "1. Open the curtains",
      "2. Put a chair on each side of every table",
      "3. Sort the spare parts into trays",
      "  - Screws and springs",
      "  - Buttons, by color",
      "",
      "Once they are open",
      "4. Leave space for bikes at the back, enough for the long one that came last time and could not turn round",
      "",
      "On the mending table",
      "- Needles and thread",
      "- Iron-on patches",
      "  - Denim",
      "    - Dark and light",
      "- Soft measuring tape",
      "",
      "Hand everyone a card with a number on it.",
      "",
      "Before closing",
      "- [ ] Match each object with its card",
      "- [ ] Photograph the repairs for the next poster",
      "  - [x] Charge the camera",
      "- [ ] Return the extra chairs",
      "- [x] Water the fern on the windowsill",
    ].join("\n"),
  },
  {
    id: "garden",
    time: "Wednesday",
    text: ["Garden through the year", ...["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"].flatMap(month => [
      "", month, "Look at what came up, write down what did not, and order what the beds will need next month.", "- [ ] Water", "- [ ] Weed",
    ])].join("\n"),
  },
  { id: "dressing", time: "Tuesday", text: "Lemon dressing\nOne lemon, olive oil, a spoonful of mustard." },
  {
    id: "long",
    time: "Dec 12",
    text: "A title that is longer than the page is wide goes on to a second line, as any paragraph does\nThe text begins under it.",
  },
  { id: "empty", time: "Dec 2", text: "" },
];

//
// Props.
//

interface NotebookProps {
  /** The note open at first. */
  readonly initialId: string;
  readonly size: WindowSize;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Library = tiwi(Column)`
  w-[220px]
  shrink-0
  h-full
  px-2
`;

const Search = tiwi.view`
  w-[180px]
  shrink
`;

//
// Component.
//

const Notebook: FC<NotebookProps> = props => {
  const { initialId, size, testID } = props;
  const [notes, setNotes] = useState(NOTES);
  const [openId, setOpenId] = useState(initialId);
  const [createdId, setCreatedId] = useState<string>();
  const editor = useRef<HostNode>(null);
  // Where each note was left. An app keeps them in its database.
  const [places, setPlaces] = useState<Readonly<Record<string, DocumentPlace>>>({});
  const items = useMemo(() => notes.map(note => {
    const { title, text } = readDocument(note.text);
    const preview = text.replace(/\n+/g, " ").trim();
    return { id: note.id, title: title || "New Note", subtitle: preview || "No additional text", accessory: note.time };
  }), [notes]);

  // Once for each note made here: going back to it in the list leaves the focus in the list.
  useLayoutEffect(() => {
    if (createdId && editor.current) {
      native.focus(editor.current);
    }
  }, [createdId]);

  const create = () => {
    const id = `new-${notes.length}`;
    setNotes([{ id, time: "Now", text: "" }, ...notes]);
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
          <IconButton icon={squarePen} label="New Note" testID={`${testID}-new`} onPress={create} />
          <IconButton icon={listTodo} label="Task List" testID={`${testID}-tasks`} onPress={() => editor.current && native.edit(editor.current, "taskList")} />
          <Search role="none"><SearchField label="Search" testID={`${testID}-search`} /></Search>
        </Toolbar>
      }
    >
      <Layout role="none">
        <Library role="none">
          <List
            label="Notes"
            items={items}
            size="regular"
            rowHeight={52}
            accessoryPlacement="title"
            selected={[openId]}
            reveal={openId}
            look="accent"
            isInSidebar
            testID={`${testID}-list`}
            onSelectionChange={ids => setOpenId(ids[0] ?? openId)}
          />
        </Library>
        <WindowContent key={openId} testID={`${testID}-page`}>
          <DocumentEditor
            label="Note"
            value={notes.find(note => note.id === openId)?.text ?? ""}
            placeholder="Title"
            testID={`${testID}-editor`}
            ref={editor}
            place={places[openId]}
            onPlaceChange={place => setPlaces(all => ({ ...all, [openId]: place }))}
            onChange={text => setNotes(all => all.map(note => note.id === openId ? { ...note, text } : note))}
          />
        </WindowContent>
      </Layout>
    </WindowFrame>
  );
};

//
// Entries.
//

export const Whole = entry("Document editor", () => <Notebook initialId="coast" size="regular" testID="document" />, { group: GROUP, size: "content", background: "sunken" });

export const Lists = entry("Lists", () => <Notebook initialId="repairs" size="regular" testID="document-lists" />, { group: GROUP, size: "content", background: "sunken" });

export const Empty = entry("Empty", () => <Notebook initialId="empty" size="regular" testID="document-empty" />, { group: GROUP, size: "content", background: "sunken" });

// Two long notes to go between: each comes back with its caret and at its scroll place.
export const Places = entry("Places", () => <Notebook initialId="repairs" size="small" testID="document-places" />, { group: GROUP, size: "content", background: "sunken" });

export const LongTitle = entry("Long title", () => <Notebook initialId="long" size="small" testID="document-long-title" />, { group: GROUP, size: "content", background: "sunken" });
