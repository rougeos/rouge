// Icons drawn in colors in a table, a list and the icon grid (T2386), for test/drawn_icons.py. Two pages,
// one at a time (`do-page`):
//   refs      each drawing as the renderer draws its SVG, with nothing of the library's between, on the
//             ground that a row or a tile of the other page has: what the controls must look like;
//   controls  three tables (selected with the focus, in a window that is not active, without the
//             focus), two lists and the grid at each of its sizes, over the same few items.
// `do-collect` renders the page again and collects what JavaScript dropped, and out-refused says what
// the native module answers to a text that is no drawing of ours.
//
// And for tests/bench/drawn_icons.py, with DRAWN_ICONS=bench: two tables of ten thousand rows, one with
// signs and one with drawings (di-signs, di-drawings), and a grid that opens with six kinds of either.
import { useReducer, useState, type FC } from "react";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { file, fileImage, fileText, folder, folderOpen, settings, type Icon as IconData } from "@rouge-kit/icons";
import { decodedImage, Image, notifyOnNextCommit, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, drawnIcons, IconGrid, List, SelectionLookContext, Table, type DrawnIcon, type IconGridSize, type ListItem, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Item {
  readonly id: string;
  readonly name: string;
  readonly icon: IconData | DrawnIcon;
}

type Ground = "plain" | "accent" | "gray" | "away" | "tile";

interface Reference {
  readonly icon: "documents" | "projects" | "pdf";
  readonly tile: number;
  readonly ground: Ground;
}

//
// Constants.
//

const FOCUSED = { focus: true };
const UNFOCUSED = {};
const ACCENT = "#f0b100";

const ITEMS: readonly Item[] = [
  { id: "rest", name: "Rest", icon: drawnIcons.documents },
  { id: "on", name: "On", icon: drawnIcons.documents },
  { id: "sign", name: "Sign", icon: file },
  { id: "pdf", name: "Paper", icon: drawnIcons.pdf },
  { id: "thumb", name: "Thumb", icon: drawnIcons.documents },
];
const TILES: readonly Item[] = [
  { id: "rest", name: "Rest", icon: drawnIcons.documents },
  { id: "on", name: "On", icon: drawnIcons.projects },
  { id: "pdf", name: "Paper", icon: drawnIcons.pdf },
  { id: "thumb", name: "Thumb", icon: drawnIcons.documents },
];
const SELECTED = ["on"];

const REFERENCES: readonly Reference[] = [
  { icon: "documents", tile: 16, ground: "plain" },
  { icon: "pdf", tile: 16, ground: "plain" },
  { icon: "documents", tile: 16, ground: "accent" },
  { icon: "documents", tile: 16, ground: "gray" },
  { icon: "documents", tile: 16, ground: "away" },
  ...[48, 64, 96].flatMap(tile => [
    { icon: "documents", tile, ground: "plain" },
    { icon: "projects", tile, ground: "tile" },
    { icon: "pdf", tile, ground: "plain" },
  ] as const),
];

const flat = decodedImage({ width: 32, height: 32, rgba: new Uint8Array(32 * 32 * 4).map((_, i) => [48, 80, 224, 255][i % 4]!) });
const thumbnail = flat.kind === "decoded" ? flat.image : undefined;

const keyOf = (r: Item) => r.id;
const nameOf = (r: Item) => r.name;
const iconOf = (r: Item) => r.icon;
const pictureOf = (r: Item) => (r.id === "thumb" ? thumbnail : undefined);
const COLUMNS: readonly TableColumn<Item>[] = [{ id: "name", title: "Name", value: nameOf, icon: iconOf, picture: pictureOf }];
const LIST: readonly ListItem[] = ITEMS.filter(r => r.id !== "thumb").map(({ id, name, icon }) => ({ id, title: name, icon }));

const host = (globalThis as unknown as { __kitHost: { apply(batch: string): number; drawOwnSvg(svg: string, side: number): unknown } }).__kitHost;
const refused = (() => {
  try {
    host.drawOwnSvg(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><desc>${"x".repeat(40_000)}</desc></svg>`, 16);
    return "drawn";
  } catch (e) {
    return (e as Error).message;
  }
})();

// The bench's.
const SIGNS: readonly IconData[] = [folder, file, fileText, fileImage, folderOpen, settings];
const DRAWINGS: readonly DrawnIcon[] = [drawnIcons.folder, drawnIcons.documents, drawnIcons.pdf, drawnIcons.image, drawnIcons.text, drawnIcons.projects];
const many = (n: number, icons: readonly (IconData | DrawnIcon)[]) => Array.from({ length: n }, (_, i) => ({ id: `r${i}`, name: `Item ${i}`, icon: icons[i % icons.length]! }));
const LONG = { signs: many(10_000, SIGNS), drawings: many(10_000, DRAWINGS) };
const FOLDER = { signs: many(24, SIGNS), drawings: many(24, DRAWINGS) };
const BENCH_COLUMNS: readonly TableColumn<Item>[] = [{ id: "name", title: "Name", value: nameOf, icon: iconOf }];
const NONE: readonly string[] = [];

//
// Props.
//

interface ReferencePictureProps {
  readonly reference: Reference;
}

interface FilesProps {
  readonly testID: string;
}

interface PlacesProps {
  readonly testID: string;
}

interface GridProps {
  readonly size: IconGridSize;
}

interface OutProps {
  readonly id: string;
  readonly value: string;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-2
  w-full
  h-full
  bg-surface-1
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const Wrap = tiwi(Line)`
  flex-wrap
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[140px]
  h-[156px]
`;

const LongPane = tiwi.view`
  flex
  flex-col
  w-[420px]
  h-[420px]
`;

const GridPane = tiwi.view`
  flex
  flex-col
`;

const OpeningPane = tiwi(GridPane)`
  grow
`;

const Under = tiwi.view`
  relative

  ${{
    ground: {
      plain: "",
      accent: "bg-accent",
      gray: "bg-fill-3",
      away: "bg-fill-2",
      tile: "",
    },
  }}
`;

const TileBack = tiwi.view`
  absolute
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const Readout = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Readout>;
};

const ReferencePicture: FC<ReferencePictureProps> = props => {
  const { reference } = props;
  const { icon, tile, ground } = reference;
  const side = tile * 1.25, back = tile + 8;
  const [bytes] = useState(() => new TextEncoder().encode(drawnIcons[icon].svg({ isSmall: tile === 16, isOnAccent: ground === "accent", accent: ACCENT })));

  return (
    <Under $ground={ground} role="none" style={{ w: side, h: side }} testID={`ref-${icon}-${tile}-${ground}`}>
      {ground === "tile" ? <TileBack role="none" style={{ abs: [(side - back) / 2, (side - back) / 2], w: back, h: back }} /> : undefined}
      <Image source={{ bytes }} isDecorative style={{ w: side, h: side }} testID={`ref-${icon}-${tile}-${ground}-picture`} />
    </Under>
  );
};

const Files: FC<FilesProps> = props => {
  const { testID } = props;

  return <Pane><Table testID={testID} label="Files" rows={ITEMS} rowKey={keyOf} columns={COLUMNS} selected={SELECTED} className="grow" /></Pane>;
};

const Places: FC<PlacesProps> = props => {
  const { testID } = props;

  return <Pane><List testID={testID} label="Places" items={LIST} selected={SELECTED} className="grow" /></Pane>;
};

const Grid: FC<GridProps> = props => {
  const { size } = props;
  // Not a whole number of points for each item, as in a window that a person has sized. At 64 there is
  // room for the first two.
  const width = { 48: 465, 64: 291, 96: 597 }[size];

  return (
    <GridPane style={{ w: width, h: size + 74 }}>
      <IconGrid label="Files" items={TILES} itemKey={keyOf} title={nameOf} icon={iconOf} picture={pictureOf} iconSize={size} selected={SELECTED} testID={`grid-${size}`} />
    </GridPane>
  );
};

const App: FC = () => {
  const [page, setPage] = useState<"refs" | "controls">("refs");
  const [round, renderAgain] = useReducer((n: number) => n + 1, 0);
  const collect = () => {
    renderAgain();
    setTimeout(renderAgain, 50);
    setTimeout(() => {
      renderAgain();
      setTimeout(() => {
        setFlagsFromString("--expose-gc");
        runInNewContext("gc")();
        setFlagsFromString("--no-expose-gc");
      }, 50);
    }, 100);
  };

  return (
    <Page>
      <Line>
        <Button testID="do-page" onPress={() => setPage(p => (p === "refs" ? "controls" : "refs"))}>Page</Button>
        <Button testID="do-collect" onPress={collect}>Collect</Button>
        <Out id="out-page" value={page} />
        <Out id="out-round" value={String(round)} />
        <Out id="out-refused" value={refused} />
      </Line>
      {page === "refs" ? <Wrap>{REFERENCES.map(r => <ReferencePicture key={`${r.icon}-${r.tile}-${r.ground}`} reference={r} />)}</Wrap> : (
        <SelectionLookContext.Provider value={FOCUSED}>
          <Line>
            <Files testID="table" />
            <view inactive><Files testID="table-away" /></view>
            <SelectionLookContext.Provider value={UNFOCUSED}><Files testID="table-gray" /></SelectionLookContext.Provider>
            <Places testID="list" />
            <view inactive><Places testID="list-away" /></view>
          </Line>
          <Line>
            <Grid size={48} />
            <Grid size={64} />
          </Line>
          <Grid size={96} />
        </SelectionLookContext.Provider>
      )}
    </Page>
  );
};

/** Opens a grid and tells what each frame showed until 0.8 s later: when it was on the screen, with how
 *  many tiles and how many of their icons. */
const Bench: FC = () => {
  const [opened, setOpened] = useState<"signs" | "drawings">();
  const [frames, setFrames] = useState("");
  const open = (icons: "signs" | "drawings") => {
    const start = performance.now(), apply = host.apply;
    const lines = new Map<unknown, readonly [tiles: number, icons: number]>();
    const sent = new Map<number, readonly number[]>();
    const shown: (readonly number[])[] = [];
    const watch = () => void notifyOnNextCommit().then(({ seq }) => shown.push([performance.now() - start, ...sent.get(seq) ?? []]));
    host.apply = batch => {
      const { seq, ops } = JSON.parse(batch);
      for (const record of ops.flatMap((op: readonly unknown[]) => (op[0] === "rd" ? op[4] : []))) {
        const filled = Object.keys(record).filter(field => record[field]);
        lines.set(record.key, [filled.filter(f => /^k\d+$/.test(f)).length, filled.filter(f => /^[dg]\d+$/.test(f)).length]);
      }
      sent.set(seq, [0, 1].map(i => [...lines.values()].reduce((sum, line) => sum + line[i]!, 0)));
      // The next one is asked for once this one is over.
      queueMicrotask(watch);
      return apply.call(host, batch);
    };
    watch();
    setOpened(icons);
    setTimeout(() => {
      host.apply = apply;
      setFrames(JSON.stringify(shown));
    }, 800);
  };

  return (
    <Page>
      <Line>
        <Button testID="do-signs" onPress={() => open("signs")}>Signs</Button>
        <Button testID="do-drawings" onPress={() => open("drawings")}>Drawings</Button>
        <Button testID="do-close" onPress={() => {
          setOpened(undefined);
          setFrames("");
        }}>Close</Button>
        <Out id="out-frames" value={frames} />
      </Line>
      {process.env["DRAWN_ICONS"] === "open" ? (
        <OpeningPane>
          {opened ? <IconGrid key={opened} label="Files" items={FOLDER[opened]} itemKey={keyOf} title={nameOf} icon={iconOf} iconSize={96} selected={NONE} testID="grid" /> : undefined}
        </OpeningPane>
      ) : (
        <Line>
          <LongPane><Table testID="di-signs" label="Signs" rows={LONG.signs} rowKey={keyOf} columns={BENCH_COLUMNS} selected={NONE} className="grow" /></LongPane>
          <LongPane><Table testID="di-drawings" label="Drawings" rows={LONG.drawings} rowKey={keyOf} columns={BENCH_COLUMNS} selected={NONE} className="grow" /></LongPane>
        </Line>
      )}
    </Page>
  );
};

render(process.env["DRAWN_ICONS"] ? <Bench /> : <App />);
