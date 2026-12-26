// The pointer shapes under test (test/cursor_shapes.py): a box for every `cursor-*` kind, a
// parent that names one over elements that do and do not, three boxes whose shape changes with a
// state that "toggle" flips without a pointer, a box dragged, and a table's column edge.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Link, Table, TextInput, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Doc { id: string; name: string; kind: string }

//
// Constants.
//

const DOCS: Doc[] = [{ id: "a", name: "Apple", kind: "Fruit" }];

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
  w-full
  h-full
  px-4
  pt-16
  bg-surface-1
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const Grid = tiwi(Line)`
  flex-wrap
`;

const Box = tiwi.view`
  w-[80px]
  h-[24px]
  shrink-0
  bg-fill-2
`;

const K_DEFAULT = tiwi(Box)`
  cursor-default
`;

const K_NONE = tiwi(Box)`
  cursor-none
`;

const K_CONTEXT_MENU = tiwi(Box)`
  cursor-context-menu
`;

const K_HELP = tiwi(Box)`
  cursor-help
`;

const K_POINTER = tiwi(Box)`
  cursor-pointer
`;

const K_PROGRESS = tiwi(Box)`
  cursor-progress
`;

const K_WAIT = tiwi(Box)`
  cursor-wait
`;

const K_CELL = tiwi(Box)`
  cursor-cell
`;

const K_CROSSHAIR = tiwi(Box)`
  cursor-crosshair
`;

const K_TEXT = tiwi(Box)`
  cursor-text
`;

const K_VERTICAL_TEXT = tiwi(Box)`
  cursor-vertical-text
`;

const K_ALIAS = tiwi(Box)`
  cursor-alias
`;

const K_COPY = tiwi(Box)`
  cursor-copy
`;

const K_MOVE = tiwi(Box)`
  cursor-move
`;

const K_NOT_ALLOWED = tiwi(Box)`
  cursor-not-allowed
`;

const K_GRAB = tiwi(Box)`
  cursor-grab
`;

const K_GRABBING = tiwi(Box)`
  cursor-grabbing
`;

const K_COL_RESIZE = tiwi(Box)`
  cursor-col-resize
`;

const K_ROW_RESIZE = tiwi(Box)`
  cursor-row-resize
`;

const K_EW_RESIZE = tiwi(Box)`
  cursor-ew-resize
`;

const K_NS_RESIZE = tiwi(Box)`
  cursor-ns-resize
`;

const K_NESW_RESIZE = tiwi(Box)`
  cursor-nesw-resize
`;

const K_NWSE_RESIZE = tiwi(Box)`
  cursor-nwse-resize
`;

const K_ZOOM_IN = tiwi(Box)`
  cursor-zoom-in
`;

const K_ZOOM_OUT = tiwi(Box)`
  cursor-zoom-out
`;

const Parent = tiwi(Line)`
  p-3
  cursor-help
  bg-fill-1
`;

const Own = tiwi(Box)`
  cursor-copy
`;

const Arrow = tiwi(Box)`
  cursor-default
`;

const Field = tiwi.view`
  w-[120px]
`;

const Selectable = tiwi.text`
  select-text
`;

const Words = tiwi.text`
  text-sm
`;

const Checked = tiwi(Box)`
  cursor-grab
  checked:cursor-grabbing
`;

const Disabled = tiwi(Box)`
  cursor-pointer
  disabled:cursor-not-allowed
`;

const Dark = tiwi(Box)`
  cursor-cell
  dark:cursor-copy
`;

const Held = tiwi(Box)`
  cursor-grab
`;

const Pane = tiwi.view`
  h-[60px]
  w-[500px]
`;

//
// Component.
//

const BOXES = [
  ["default", K_DEFAULT],
  ["none", K_NONE],
  ["context-menu", K_CONTEXT_MENU],
  ["help", K_HELP],
  ["pointer", K_POINTER],
  ["progress", K_PROGRESS],
  ["wait", K_WAIT],
  ["cell", K_CELL],
  ["crosshair", K_CROSSHAIR],
  ["text", K_TEXT],
  ["vertical-text", K_VERTICAL_TEXT],
  ["alias", K_ALIAS],
  ["copy", K_COPY],
  ["move", K_MOVE],
  ["not-allowed", K_NOT_ALLOWED],
  ["grab", K_GRAB],
  ["grabbing", K_GRABBING],
  ["col-resize", K_COL_RESIZE],
  ["row-resize", K_ROW_RESIZE],
  ["ew-resize", K_EW_RESIZE],
  ["ns-resize", K_NS_RESIZE],
  ["nesw-resize", K_NESW_RESIZE],
  ["nwse-resize", K_NWSE_RESIZE],
  ["zoom-in", K_ZOOM_IN],
  ["zoom-out", K_ZOOM_OUT],
] as const;

const App: FC = () => {
  const [isOn, setIsOn] = useState(false);
  const [width, setWidth] = useState(200);
  const columns: TableColumn<Doc>[] = [
    { id: "name", title: "Name", value: d => d.name, width, isResizable: true },
    { id: "kind", title: "Kind", value: d => d.kind },
  ];

  return (
    <Page>
      <Grid>
        {BOXES.map(([kind, Kind]) => <Kind key={kind} testID={`k-${kind}`} />)}
      </Grid>
      <Parent testID="parent">
        <Box testID="i-plain" />
        <Own testID="i-own" />
        <Arrow testID="i-default" />
        <Button testID="i-button">Button</Button>
        <Field><TextInput label="Inside" testID="i-field" /></Field>
        <Selectable testID="i-selectable">Selectable words</Selectable>
        <Words><Link testID="i-link" onPress={() => {}}>A link</Link></Words>
      </Parent>
      <Line>
        <Button testID="o-button">Button</Button>
        <Field><TextInput label="Outside" testID="o-field" /></Field>
        <Selectable testID="o-selectable">Selectable words</Selectable>
        <Words><Link testID="o-link" onPress={() => {}}>A link</Link></Words>
      </Line>
      <Line>
        <Button testID="toggle" onPress={() => setIsOn(on => !on)}>Toggle</Button>
        <Checked testID="c-checked" role="checkbox" aria-label="Checked" aria-checked={isOn} />
        <Disabled testID="c-disabled" role="button" aria-label="Disabled" disabled={isOn} />
        <Line appearance={isOn ? "dark" : "light"}><Dark testID="c-dark" /></Line>
        <Held testID="d-grab" role="button" aria-label="Held" onPress={() => {}} />
        <Box testID="bg" />
      </Line>
      <Pane>
        <Table label="Docs" testID="t" columns={columns} rows={DOCS} rowKey={d => d.id} onColumnResize={(_, w) => setWidth(w)} />
      </Pane>
    </Page>
  );
};

render(<App />);
