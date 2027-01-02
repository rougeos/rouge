// The icon grid, for test/icon_grid.py (T777): a grid that fills its window over made-up files, of
// six, thirty-eight or ten thousand, in a room narrower than one item, or with a name's field open, with long names, a picture, a missing one and a disabled item,
// a window command on Space, and readouts of what the grid told its app.
import { useCallback, useMemo, useRef, useState, type FC } from "react";
import { CommandWindow, defineShortcuts, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { fileImage, fileText, type Icon as IconData } from "@rouge-kit/icons";
import { decodedImage, render, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, IconGrid, Row, type ItemEdit } from "../../src/index.ts";

//
// Types.
//

interface Item {
  readonly id: string;
  readonly name: string;
  readonly icon: IconData;
  readonly picture?: "drawn" | "missing";
  readonly isLocked?: boolean;
  /** A plain file beside folders: it opens nothing. */
  readonly isFile?: boolean;
}

/** An app as an item: installed, being removed or installed, or uninstalled with its data kept. */
interface AppItem {
  readonly id: string;
  readonly name: string;
  readonly state?: "uninstalled" | "installing";
}

type Count = "few" | "base" | "many" | "narrow" | "edit";

//
// Constants.
//

const KEYMAP = defineShortcuts([ShowQuickLook], { "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"] });
const SPECIAL: Record<number, Omit<Item, "id" | "icon"> & { readonly icon?: IconData }> = {
  3: { name: "Quarterly Figures and Forecast for the Northern Region, Final Version 3.xlsx" },
  7: { name: "Locked", isLocked: true },
  8: { name: "Harbor.png", icon: fileImage, picture: "drawn" },
  9: { name: "Lost.png", icon: fileImage, picture: "missing" },
  11: { name: "Read me.txt", isFile: true },
  13: { name: "Quarterly Figures and Forecast for the Northern Region, Final Version 4.xlsx" },
  21: { name: "Meadow" },
};

const files = (n: number): readonly Item[] => Array.from({ length: n }, (_, i) => ({
  id: `n${String(i + 1).padStart(5, "0")}`, icon: fileText, ...(SPECIAL[i + 1] ?? { name: `Item ${i + 1}` }),
}));
const SETS: Record<Count, readonly Item[]> = { few: files(6), base: files(38), many: files(10_000), narrow: files(6), edit: files(38) };
const APPS: readonly AppItem[] = [{ id: "writer", name: "Writer" }, { id: "sketch", name: "Sketch", state: "uninstalled" }];
const SAID = { uninstalled: "Uninstalled, data kept", installing: "Installing" } as const;
/** Open from the grid's first frame, on an item the keyboard is not at. */
const EDIT: ItemEdit = { item: "n00020", label: "Name", text: "Item 20", onCommit: () => {}, onCancel: () => {} };

const keyOf = (f: Item) => f.id;
const nameOf = (f: Item) => f.name;
const iconOf = (f: Item) => f.icon;
const isLocked = (f: Item) => !!f.isLocked;
const isFolder = (f: Item) => !f.isFile;
const appKey = (a: AppItem) => a.id;
const appName = (a: AppItem) => a.name;
const appSign = () => fileText;
const appOf = () => ({ icon: undefined });
const isGone = (a: AppItem) => !!a.state;
const saidOf = (a: AppItem) => a.state && SAID[a.state];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

interface QuickLooksProps {
  readonly onLook: () => void;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

// Where the grid is: the window, or a room narrower than one item.
const Room = tiwi(Column)`
  grow
  min-h-0

  ${{
    narrow: "w-[100px]",
  }}
`;

const Bar = tiwi(Row)`
  shrink-0
  gap-controls
  p-controls
`;

const Status = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;

  return <Status testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Status>;
};

const QuickLooks: FC<QuickLooksProps> = props => {
  const { onLook } = props;
  useCommandHandler(ShowQuickLook, onLook);
  return undefined;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [count, setCount] = useState<Count | "apps">("base");
  const [apps, setApps] = useState(APPS);
  const [selected, setSelected] = useState<readonly string[]>([]);
  const [opened, setOpened] = useState<readonly string[]>([]);
  const [looks, setLooks] = useState(0);
  const [inView, setInView] = useState<readonly string[]>([]);
  // One letter a call of `onSelectionChange`: "s" for a change of a sweep that goes on, "F" for a final one.
  const [told, setTold] = useState("");
  // The milliseconds between the changes of the last sweep, said when it ends: "median p95 count".
  const ticks = useRef<number[]>([]);
  const [pace, setPace] = useState("");
  const harbor = useMemo(() => {
    const made = decodedImage({ width: 64, height: 32, rgba: new Uint8Array(64 * 32 * 4).map((_, i) => (i % 4 === 3 ? 255 : i % 4 === 0 ? 200 : 60)) });
    return made.kind === "decoded" ? made.image : undefined;
  }, []);
  const picture = useCallback((f: Item): DecodedImage | undefined => (f.picture === "drawn" ? harbor : undefined), [harbor]);
  const show = (next: Count | "apps") => {
    setCount(next);
    setApps(APPS);
    setSelected([]);
    setOpened([]);
    setLooks(0);
    setTold("");
  };

  return (
    <CommandWindow registry={registry}>
      <QuickLooks onLook={() => setLooks(n => n + 1)} />
      <Page>
        <Bar role="none">
          <Button testID="do-few" onPress={() => show("few")}>Few</Button>
          <Button testID="do-base" onPress={() => show("base")}>Base</Button>
          <Button testID="do-many" onPress={() => show("many")}>Many</Button>
          <Button testID="do-narrow" onPress={() => show("narrow")}>Narrow</Button>
          <Button testID="do-edit" onPress={() => show("edit")}>Edit</Button>
          <Button testID="do-apps" onPress={() => show("apps")}>Apps</Button>
          <Button testID="do-install" onPress={() => setApps([{ id: "writer", name: "Writer", state: "installing" }, { id: "sketch", name: "Sketch" }])}>Install</Button>
          <Out id="out-selected" value={selected.join(",")} />
          <Out id="out-opened" value={opened.join(",")} />
          <Out id="out-looks" value={String(looks)} />
          <Out id="out-told" value={told} />
          <Out id="out-pace" value={pace} />
          <Out id="out-view" value={`${inView.length}:${inView[0] ?? ""}`} />
        </Bar>
        <Room role="none" $narrow={count === "narrow"}>
          {count === "apps" ? (
            <IconGrid label="Apps" items={apps} itemKey={appKey} title={appName} icon={appSign} app={appOf} isAbsent={isGone} description={saidOf} testID="apps" />
          ) : (
            <IconGrid key={count} label="Files" items={SETS[count]} itemKey={keyOf} title={nameOf} icon={iconOf} picture={picture} isDisabled={isLocked} isOpenable={isFolder}
              selected={selected} edit={count === "edit" ? EDIT : undefined} shouldAutoFocus testID="grid" onSelectionChange={(keys, isFinal) => {
                setSelected(keys);
                setTold(t => (t + (isFinal ? "F" : "s")).slice(-200));
                ticks.current.push(performance.now());
                if (isFinal) {
                  const gaps = ticks.current.slice(1).map((at, i) => at - ticks.current[i]!).sort((a, b) => a - b);
                  setPace(`${gaps[gaps.length >> 1]?.toFixed(1)} ${gaps[Math.floor(gaps.length * 0.95)]?.toFixed(1)} ${gaps.length}`);
                  ticks.current = [];
                }
              }}
              onOpen={keys => setOpened(o => [...o, ...keys])} onItemsInView={setInView} />
          )}
        </Room>
      </Page>
    </CommandWindow>
  );
};

render(<App />);
