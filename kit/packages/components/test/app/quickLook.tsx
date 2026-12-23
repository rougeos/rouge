// Quick Look over a list that lies under it, on real files (test/quick_look.py, T102): twenty
// pictures written to QL_DIR at the start, each opened after its own delay: the first and the last two
// after QL_LATE ms (1.5 s), the others after 0.1 s. The readouts: the row selected, what the panel asked for, how many
// files are open, how often Space ran the command, and how often a held Space came again. The keys
// arrive as an app's do: Space at the list's scope, Escape at the panel. QL_FROM=table shows the
// files in a table, QL_START names the row selected at the start.
import { writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { join } from "node:path";
import { useEffect, useState, type FC } from "react";
import { CloseQuickLook, CommandScope, CommandWindow, defineShortcuts, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { addKeyListener, decodedImage, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { List, QuickLook, Table, type QuickLookItem, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const DIR = process.env.QL_DIR ?? "";
const IS_TABLE = process.env.QL_FROM === "table";
const START = process.env.QL_START ?? "f0";
const LATE_MS = Number(process.env.QL_LATE ?? 1500);
const COLORS = ["#c03030", "#3050c0"];
const KEYMAP = defineShortcuts([ShowQuickLook, CloseQuickLook], {
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
});
const handles = { open: 0, listeners: new Set<() => void>() };

const square = (color: string) => new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200"><rect width="200" height="200" fill="${color}"/></svg>`);

const thumbnail = () => {
  const made = decodedImage({ width: 16, height: 16, rgba: new Uint8Array(16 * 16 * 4).map((_, i) => [48, 160, 64, 255][i % 4]!) });
  if (made.kind !== "decoded") throw new Error(`refused: ${made.kind}`);
  return made.image;
};

const ITEMS: readonly QuickLookItem[] = Array.from({ length: 20 }, (_, i) => {
  const path = join(DIR, `${i}.svg`);
  writeFileSync(path, square(COLORS[i % 2]!));
  return {
    id: `f${i}`,
    name: `Picture ${i}.svg`,
    kind: "image/svg+xml",
    thumbnail: thumbnail(),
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

  return (
    <>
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
    </>
  );
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <Page>
        <CommandScope name="files" className="grow">
          <Files />
        </CommandScope>
      </Page>
    </CommandWindow>
  );
};

render(<App />);
