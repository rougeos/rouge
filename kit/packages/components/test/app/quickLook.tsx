// Quick Look over a list that lies under it, on real files (test/quick_look.py, T102): twenty
// pictures written to QL_DIR at the start, each opened after its own delay: the first and the last two
// after QL_LATE ms (1.5 s), the others after 0.1 s. The readouts: the row selected, what the panel asked for, how many
// files are open, how often Space ran the command, and how often a held Space came again. The keys
// arrive as an app's do: Space at the list's scope, Escape at the panel. The machine has no picture
// helper: a file's text is the color of its picture, and the panel's own hook reads it by that, so
// that the opens, the closes and the late files are the real ones. QL_FROM=table shows the
// files in a table, QL_START names the row selected at the start. QL_CANCEL=1 puts a Cancel button, a
// menu and a button that opens a dialog above the list: each hears Escape in its turn (T1070).
// QL_ROOM is for test/quick_look_room.py (T2324): the first file is damaged, and the list lies between a
// title bar and a row of buttons, 48 points each, with no readouts. `window`: the panel is an app's,
// over the window; `container`: a preview's, drawn in place over the list. QL_BARS gives the bottom the
// save dialog's own rows: `problem`, a line under the name; `filter`, a menu above; or `both`. The
// button above the list changes them while the panel is open: gone, back, and then the line longer.
import { readSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { join } from "node:path";
import { useEffect, useState, type FC } from "react";
import { CloseQuickLook, CommandScope, CommandWindow, defineShortcuts, NextPage, PreviousPage, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import type { readPicture } from "@rouge-kit/pictures";
import { addKeyListener, decodedImage, fake, Fakes, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Dialog, List, Menu, Preview, QuickLook, Row, Table, type QuickLookItem, type TableColumn } from "../../src/index.ts";
import { usePictureReadBy, useQuickLookPicture } from "../../src/useQuickLookPicture.ts";

//
// Constants.
//

const DIR = process.env.QL_DIR ?? "";
const IS_TABLE = process.env.QL_FROM === "table";
const START = process.env.QL_START ?? "f0";
const HAS_CANCEL = process.env.QL_CANCEL === "1";
const ROOM = process.env.QL_ROOM;
const BARS = process.env.QL_BARS;
/** Two lines in a window 680 points wide. */
const LONG_NOTICE = "Choose a name that is free in this folder, and one that a file may have on every disk: no slash, no colon and no point at its start, please.";
const LATE_MS = Number(process.env.QL_LATE ?? 1500);
const COLORS = ["#c03030", "#3050c0"];
const KEYMAP = defineShortcuts([ShowQuickLook, CloseQuickLook, PreviousPage, NextPage], {
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
  "go.previousPage": STANDARD_SHORTCUTS["go.previousPage"],
  "go.nextPage": STANDARD_SHORTCUTS["go.nextPage"],
});
const handles = { open: 0, listeners: new Set<() => void>() };

/** A square of one color, given as `#rrggbb`. */
const square = (color: string, side: number) => {
  const rgba = [...Buffer.from(color.slice(1), "hex"), 255];
  const made = decodedImage({ width: side, height: side, rgba: new Uint8Array(side * side * 4).map((_, i) => rgba[i % 4]!) });
  if (made.kind !== "decoded") throw new Error(`refused: ${made.kind}`);
  return made.image;
};

/** As long as a color. */
const DAMAGED = "damaged";

/** In the picture helper's place. */
const readColor: typeof readPicture = async ({ file }) => {
  const text = Buffer.alloc(7);
  readSync(file.fd, text, 0, text.length, 0);
  if (String(text) === DAMAGED) return { kind: "damaged" };
  return { kind: "picture", image: square(String(text), 200), format: "png", original: { width: 200, height: 200, unit: "pixels" }, page: 1, pages: 1 };
};
const FAKES = [fake(useQuickLookPicture, item => usePictureReadBy(item, readColor))];

const ITEMS: readonly QuickLookItem[] = Array.from({ length: 20 }, (_, i) => {
  const path = join(DIR, `${i}.png`);
  writeFileSync(path, ROOM && i === 0 ? DAMAGED : COLORS[i % 2]!);
  return {
    id: `f${i}`,
    name: `Picture ${i}.png`,
    kind: "image/png",
    thumbnail: square("#30a040", 16),
    open: async () => {
      await new Promise(done => setTimeout(done, i === 0 || i >= 18 ? LATE_MS : 100));
      const file = await open(path, "r");
      const close = file.close.bind(file);
      const count = (by: number) => {
        handles.open += by;
        handles.listeners.forEach(listener => listener());
      };
      count(1);
      file.close = async () => {
        await close();
        count(-1);
      };
      return file;
    },
  };
});
const ROWS = ITEMS.map(({ id, name }) => ({ id, title: name }));
const COLUMNS: readonly TableColumn<QuickLookItem>[] = [{ id: "name", title: "Name", value: ({ name }) => name }];
const rowKey = ({ id }: QuickLookItem) => id;

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: unknown;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi.view`
  flex
  flex-col
  flex-1
  min-h-0
`;

const Bar = tiwi(Row)`
  shrink-0
  items-center
  justify-end
  gap-2
  px-3
  h-12
`;

// The save dialog's rows, as tall as there (apps/files/src/fileDialog.tsx, saveActions.tsx).
const FilterBar = tiwi(Row)`
  shrink-0
  items-center
  ps-[164px]
  pb-2
`;

const SaveBar = tiwi(Row)`
  shrink-0
  items-start
  justify-end
  gap-2
  px-3
  pt-1
  pb-3
`;

const Name = tiwi.view`
  flex-1
  min-w-0
`;

// Under a field 28 points high and a gap of 6.
const Problem = tiwi.text`
  pt-[34px]
  text-xs
  whitespace-normal
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const Files: FC = () => {
  const [selected, setSelected] = useState(START);
  const [isLooking, setIsLooking] = useState(false);
  const [isAsking, setIsAsking] = useState(false);
  const [change, setChange] = useState(0);
  const hasBars = change !== 1;
  const [said, setSaid] = useState<string[]>([]);
  const [opened, setOpened] = useState(0);
  useState(() => handles.listeners.add(() => setOpened(handles.open)));
  const at = ITEMS.findIndex(({ id }) => id === selected);
  const [runs, setRuns] = useState(0);
  const [repeats, setRepeats] = useState(0);
  useEffect(() => addKeyListener(e => {
    if (e.key === " " && e.repeat) {
      setRepeats(n => n + 1);
    }
  }), []);
  useCommandHandler(ShowQuickLook, () => {
    setRuns(runs + 1);
    setIsLooking(!isLooking);
  });

  if (ROOM) {
    const panel = isLooking ? <QuickLook item={ITEMS[at]!} testID="ql" onStep={() => {}} onClose={() => setIsLooking(false)} /> : undefined;
    return (
      <>
        <Bar><Button testID="above" onPress={() => setChange(change + 1)}>Search</Button></Bar>
        <Pane testID="room">
          <List label="Pictures" items={ROWS} selected={[selected]} shouldAutoFocus testID="files" onSelectionChange={ids => setSelected(ids[0] ?? selected)} />
          {ROOM === "container" ? <Preview>{panel}</Preview> : panel}
        </Pane>
        {BARS && hasBars && BARS !== "problem" ? <FilterBar><Button size="large" testID="filter" onPress={() => {}}>All Files</Button></FilterBar> : undefined}
        {BARS ? (
          <SaveBar>
            <Name>{hasBars && BARS !== "filter" ? <Problem testID="problem">{change < 3 ? "Choose a name that is free." : LONG_NOTICE}</Problem> : undefined}</Name>
            <Button size="large" testID="cancel" onPress={() => {}}>Cancel</Button>
            <Button size="large" variant="primary" testID="attach" onPress={() => {}}>Save</Button>
          </SaveBar>
        ) : (
          <Bar>
            <Button testID="cancel" onPress={() => {}}>Cancel</Button>
            <Button variant="primary" testID="attach" onPress={() => {}}>Attach</Button>
          </Bar>
        )}
      </>
    );
  }
  return (
    <>
      {HAS_CANCEL ? (
        <Row>
          <Button isCancel testID="cancel" onPress={() => setSaid([...said, "cancel"])}>Cancel</Button>
          <Menu testID="menu" label="Actions" entries={[{ value: "one", label: "One" }]} onAction={() => {}} trigger={<Button>Actions</Button>} />
          <Button testID="ask" onPress={() => setIsAsking(true)}>Ask</Button>
        </Row>
      ) : undefined}
      <Pane>
        {IS_TABLE ? (
          <Table label="Pictures" rows={ITEMS} rowKey={rowKey} columns={COLUMNS} selected={[selected]} shouldAutoFocus testID="files" onSelectionChange={ids => setSelected(ids[0] ?? selected)} />
        ) : (
          <List label="Pictures" items={ROWS} selected={[selected]} shouldAutoFocus testID="files" onSelectionChange={ids => setSelected(ids[0] ?? selected)} />
        )}
      </Pane>
      <Out id="out-selected" v={selected} />
      <Out id="out-said" v={said.join(",")} />
      <Out id="out-open" v={opened} />
      <Out id="out-runs" v={runs} />
      <Out id="out-repeats" v={repeats} />
      {isLooking ? (
        <QuickLook
          item={ITEMS[at]!}
          testID="ql"
          onStep={by => {
            setSaid([...said, String(by)]);
            setSelected(ITEMS[at + by]?.id ?? selected);
          }}
          onOpen={() => setSaid([...said, `open ${selected}`])}
          onClose={() => {
            setSaid([...said, "close"]);
            setIsLooking(false);
          }}
        />
      ) : undefined}
      {isAsking ? (
        <Dialog
          title="Sure?"
          testID="dialog"
          onConfirm={() => setIsAsking(false)}
          onCancel={() => {
            setSaid([...said, "dialog"]);
            setIsAsking(false);
          }}
        />
      ) : undefined}
    </>
  );
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <Page testID="page">
        <Fakes fakes={FAKES}>
          <CommandScope name="files" className="grow">
            <Files />
          </CommandScope>
        </Fakes>
      </Page>
    </CommandWindow>
  );
};

render(<App />);
