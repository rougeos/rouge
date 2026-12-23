// Quick Look over a list of files (T102), with pictures drawn in code: a small one at once and the
// file's own after a delay the entry sets, a damaged file, one that is no picture, a very tall and
// a very wide picture. The panel's look is plain until its round (T650).
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import {
  CloseQuickLook, CommandScope, CommandWindow, defineShortcuts, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry,
} from "@rouge-kit/commands";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { fileText, image } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { List } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { QuickLook, type QuickLookItem } from "./quickLook.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { useQuickLookPicture, type QuickLookPicture, type QuickLookPictureController } from "./useQuickLookPicture.ts";

//
// Types.
//

interface Sample {
  readonly item: QuickLookItem;
  /** What the file turns out to hold, after the delay. */
  readonly result: QuickLookPictureController;
}

//
// Constants.
//

const GROUP = "Components/Quick Look";
const SIZE = [980, 560] as const;

/** Hills under a sky, `width` by `height`, in square cells of a color each, `cells` along the
 *  longer side: few for a thumbnail, many for the picture. */
function scene(width: number, height: number, hue: number, cells: number): QuickLookPicture {
  const cell = Math.max(width, height) / cells;
  const columns = Math.ceil(width / cell);
  const rows = Math.ceil(height / cell);
  const squares = Array.from({ length: columns * rows }, (_, i) => {
    const [column, row] = [i % columns, Math.floor(i / columns)];
    const [x, y] = [(column + 0.5) / columns, (row + 0.5) / rows];
    const isHill = y > 0.62 + 0.12 * Math.sin(x * 9 + hue);
    const color = isHill ? `hsl(${hue + 90} 35% ${Math.round(52 - y * 25)}%)` : `hsl(${hue} 70% ${Math.round(52 + y * 40)}%)`;
    // Larger than its cell, the next ones drawn over it: no seam between two when scaled.
    return `<rect x="${column * cell}" y="${row * cell}" width="${cell * 1.5}" height="${cell * 1.5}" fill="${color}"/>`;
  });
  return {
    bytes: new TextEncoder().encode(
      `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" shape-rendering="crispEdges">${squares.join("")}</svg>`,
    ),
  };
}

/** A sample whose file is never opened: the entry stands in for the reading of it. */
function sample(name: string, kind: string, thumbnail: QuickLookPicture | undefined, result: Partial<QuickLookPictureController>): Sample {
  return {
    item: { id: name, name, kind, thumbnail, open: () => Promise.reject(new Error("a canvas entry has no files")) },
    result: { picture: undefined, failure: undefined, ...result },
  };
}

const SAMPLES: readonly Sample[] = [
  sample("Lake at dusk.jpg", "image/jpeg", scene(1600, 1000, 210, 14), { picture: scene(1600, 1000, 210, 64) }),
  sample("Coastal trail.jpg", "image/jpeg", scene(1500, 1000, 20, 14), { picture: scene(1500, 1000, 20, 64) }),
  sample("Bell tower.png", "image/png", scene(400, 3200, 260, 24), { picture: scene(400, 3200, 260, 128) }),
  sample("Highland panorama.png", "image/png", scene(6400, 400, 190, 32), { picture: scene(6400, 400, 190, 200) }),
  sample("No thumbnail yet.png", "image/png", undefined, { picture: scene(1200, 1200, 330, 64) }),
  sample("Damaged.jpg", "image/jpeg", undefined, { failure: "corrupt" }),
  sample("Garden plan.pdf", "application/pdf", undefined, { failure: "unsupported" }),
];

const RESULTS = new Map(SAMPLES.map(({ item, result }) => [item.id, result]));
const FILES = SAMPLES.map(({ item }) => ({ id: item.id, title: item.name, icon: item.kind.startsWith("image/") ? image : fileText }));
const DELAYS = [{ value: "0", label: "At Once" }, { value: "600", label: "0.6 s" }, { value: "3000", label: "3 s" }];
const KEYMAP = defineShortcuts([ShowQuickLook, CloseQuickLook], {
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
});
const WAITING: QuickLookPictureController = { picture: undefined, failure: undefined };

/** In place of the reading of a file: the sample's result, `delay` ms after the item is shown. */
function useDelayedPicture(item: QuickLookItem, delay: number): QuickLookPictureController {
  const [isReady, setIsReady] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setIsReady(true), delay);
    return () => clearTimeout(timer);
  }, []);
  return isReady ? RESULTS.get(item.id) ?? WAITING : WAITING;
}

//
// Props.
//

interface BrowserProps {
  readonly selected: string;
  readonly testID: string;
  readonly onSelect: (id: string) => void;
}

interface StillProps {
  /** The sample shown. */
  readonly name: string;
  readonly isWaiting?: boolean;
}

//
// Style.
//

const Room = tiwi.view`
  relative
  flex
  flex-col
  gap-3
  p-6
  w-full
  h-full
`;

const Pane = tiwi(Column)`
  w-[300px]
  h-[280px]
`;

const Controls = tiwi(Column)`
  gap-3
`;

const Note = tiwi.text`
  w-[300px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const Browser: FC<BrowserProps> = props => {
  const { selected, testID, onSelect } = props;
  const [isLooking, setIsLooking] = useState(true);
  const at = SAMPLES.findIndex(({ item }) => item.id === selected);
  const shown = SAMPLES[at];
  useCommandHandler(ShowQuickLook, () => setIsLooking(!isLooking), { isEnabled: shown !== undefined });

  return (
    <>
      <Pane>
        <List label="Files" items={FILES} selected={[selected]} testID={`${testID}-list`} onSelectionChange={ids => onSelect(ids[0] ?? selected)} shouldAutoFocus />
      </Pane>
      {isLooking && shown ? (
        <QuickLook
          item={shown.item}
          testID={`${testID}-panel`}
          onStep={by => onSelect(SAMPLES[at + by]?.item.id ?? selected)}
          onOpen={() => {}}
          onClose={() => setIsLooking(false)}
        />
      ) : undefined}
    </>
  );
};

const Stepping: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [selected, setSelected] = useState(SAMPLES[0]!.item.id);
  const [delay, setDelay] = useState("600");

  return (
    <CommandWindow registry={registry}>
      <Room>
        <Controls role="group" aria-label="Try it">
          <Note>Press a file, then the arrows. Space shows and dismisses the panel, Escape dismisses it. The file’s own picture comes after:</Note>
          <SegmentedControl label="Delay" options={DELAYS} value={delay} onChange={setDelay} testID="ql-delay" />
        </Controls>
        <Fakes fakes={[fake(useQuickLookPicture, item => useDelayedPicture(item, Number(delay)))]}>
          <CommandScope name="files">
            <Browser selected={selected} testID="ql" onSelect={setSelected} />
          </CommandScope>
        </Fakes>
      </Room>
    </CommandWindow>
  );
};

const Still: FC<StillProps> = props => {
  const { name, isWaiting } = props;
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <Room>
        <Fakes fakes={[fake(useQuickLookPicture, item => isWaiting ? WAITING : RESULTS.get(item.id) ?? WAITING)]}>
          <QuickLook item={SAMPLES.find(({ item }) => item.id === name)!.item} testID="ql" onStep={() => {}} onOpen={() => {}} onClose={() => {}} />
        </Fakes>
      </Room>
    </CommandWindow>
  );
};

//
// Entries.
//

const settings = { group: GROUP, size: SIZE, padding: 0 };
// The thumbnail is there from the first frame; the file's own picture, and its size, come after it.
const loading = { ...settings, moving: ["ql-picture", "ql-size"] };

export const Browse = entry("Over a List of Files", () => <Preview><Stepping /></Preview>, { ...settings, moving: true, keywords: ["preview"] });
export const Waiting = entry("Waiting for the Picture", () => <Preview><Still name="Lake at dusk.jpg" isWaiting /></Preview>, { ...settings, moving: ["ql-loading"] });
export const Shown = entry("Picture", () => <Preview><Still name="Lake at dusk.jpg" /></Preview>, loading);
export const Tall = entry("Very Tall", () => <Preview><Still name="Bell tower.png" /></Preview>, loading);
export const Wide = entry("Very Wide", () => <Preview><Still name="Highland panorama.png" /></Preview>, loading);
export const Damaged = entry("Damaged", () => <Preview><Still name="Damaged.jpg" /></Preview>, settings);
export const NoPreview = entry("No Preview", () => <Preview><Still name="Garden plan.pdf" /></Preview>, settings);
