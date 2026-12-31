// Quick Look over a list of files (T102), with pictures drawn in code: a small one at once and the
// file's own after a delay the entry sets, a damaged file, one that is no picture, a very tall and
// a very wide picture. Its two looks are side by side here until the owner has chosen (T650).
import { closeSync, openSync } from "node:fs";
import { useEffect, useMemo, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import {
  CloseQuickLook, CommandScope, CommandWindow, defineShortcuts, NextPage, PreviousPage, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry,
} from "@rouge-kit/commands";
import { decodedImage, fake, Fakes, Image, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { fileText, image } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { List } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { QuickLook, type QuickLookItem } from "./quickLook.tsx";
import { drawSamplePage, readLockedSample, readSamplePage } from "./quickLookSamplePages.ts";
import { LARGEST_PICTURE, type QuickLookLook } from "./quickLookSize.ts";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { usePagesReadBy, useQuickLookPages } from "./useQuickLookPages.ts";
import type { DocumentPage, DocumentPagesController } from "./useDocumentPages.ts";
import { useQuickLookPicture, type QuickLookPictureController } from "./useQuickLookPicture.ts";
import { WindowControl } from "./windowControl.tsx";
import { WindowTitle } from "./windowTitle.tsx";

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

const LOCKED = "Contract.pdf";
const GROUP = "Components/Quick Look";
const SIZE = [980, 560] as const;

/** The longer side of the panel's picture area at a display's scale of 2, and of a thumbnail, in
 *  pixels: what a decoder is asked for, whatever the file's size. */
const DRAWN = 2 * LARGEST_PICTURE.width;
const SMALL = 64;

/** Hills under a sky, in the shape of a picture of `width` by `height`, `longer` pixels on its
 *  longer side. */
function scene(width: number, height: number, hue: number, longer: number): DecodedImage {
  const scale = longer / Math.max(width, height);
  const [w, h] = [Math.round(width * scale), Math.round(height * scale)];
  const rgba = new Uint8Array(w * h * 4);
  for (let row = 0; row < h; row++) {
    const y = (row + 0.5) / h;
    const sky = [...rgb(hue, 0.7, 0.52 + y * 0.4), 255];
    const hill = [...rgb(hue + 90, 0.35, 0.52 - y * 0.25), 255];
    for (let column = 0; column < w; column++) {
      const x = (column + 0.5) / w;
      rgba.set(y > 0.62 + 0.12 * Math.sin(x * 9 + hue) ? hill : sky, (row * w + column) * 4);
    }
  }
  const picture = decodedImage({ width: w, height: h, rgba });
  if (picture.kind !== "decoded") {
    throw new Error(`a sample's pixels are refused: ${picture.kind}`);
  }
  return picture.image;
}

/** A color of the hue, saturation and lightness given, in bytes. */
function rgb(hue: number, saturation: number, lightness: number): readonly number[] {
  const reach = saturation * Math.min(lightness, 1 - lightness);
  return [0, 8, 4].map(n => {
    const k = (n + hue / 30) % 12;
    return Math.round(255 * (lightness - reach * Math.max(-1, Math.min(k - 3, 9 - k, 1))));
  });
}

/** A file of the list, never opened: the entry stands in for the reading of it. */
function sample(name: string, kind: string, thumbnail: DecodedImage | undefined, result: Partial<QuickLookPictureController>): Sample {
  return {
    item: { id: name, name, kind, thumbnail, open: () => Promise.reject(new Error("a canvas entry has no files")) },
    result: { picture: undefined, failure: undefined, ...result },
  };
}

/** A file that holds a picture of `width` by `height`. */
function pictured(name: string, kind: string, width: number, height: number, hue: number, hasThumbnail = true): Sample {
  return sample(name, kind, hasThumbnail ? scene(width, height, hue, SMALL) : undefined, {
    picture: { pixels: scene(width, height, hue, DRAWN), originalSize: { width, height } },
  });
}

/** A PDF, whose pages come from `quickLookSamplePages.ts`. The panel keeps a file open while it reads
 *  one, so there is one, which nothing reads: the running program's own. */
function documented(name: string): Sample {
  const { item, result } = sample(name, "application/pdf", undefined, {});
  return {
    item: {
      ...item,
      open: async () => {
        const fd = openSync(process.execPath, "r");
        return { fd, close: async () => closeSync(fd) };
      },
    },
    result,
  };
}

/** Kept while the canvas runs, as an app keeps it with its window's state. */
let areThumbnailsKept = false;

let made: readonly Sample[] | undefined;

/** The files, their pictures drawn when an entry first asks: the canvas's start does not wait. */
const samples = () => made ??= [
  pictured("Lake at dusk.jpg", "image/jpeg", 1600, 1000, 210),
  pictured("Coastal trail.jpg", "image/jpeg", 1000, 1500, 20),
  pictured("Orchard.jpg", "image/jpeg", 1400, 1400, 100),
  pictured("Bell tower.png", "image/png", 400, 3200, 260),
  pictured("Desert hills.png", "image/png", 6400, 400, 190),
  pictured("Small stamp.png", "image/png", 160, 120, 300),
  pictured("No thumbnail yet.png", "image/png", 1200, 1200, 330, false),
  sample("Damaged.jpg", "image/jpeg", undefined, { failure: "corrupt" }),
  documented("Garden plan.pdf"),
  documented(LOCKED),
  sample("Notes.txt", "text/plain", undefined, { failure: "unsupported" }),
];

const sampleOf = (id: string) => samples().find(({ item }) => item.id === id);
const DELAYS = [{ value: "0", label: "At Once" }, { value: "600", label: "0.6 s" }, { value: "3000", label: "3 s" }];
const KEYMAP = defineShortcuts([ShowQuickLook, CloseQuickLook, PreviousPage, NextPage], {
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
  "go.previousPage": STANDARD_SHORTCUTS["go.previousPage"],
  "go.nextPage": STANDARD_SHORTCUTS["go.nextPage"],
});
/** In place of the reading of a PDF. */
const PAGES = fake(useQuickLookPages, (item, inView, thumbnailsInView) => usePagesReadBy(item, inView, thumbnailsInView, item.name === LOCKED ? readLockedSample : readSamplePage));
/** A PDF with its first pages there from the first frame, for a still. */
let drawn: DocumentPagesController | undefined;
const drawnPages = () => drawn ??= {
  count: 12,
  shape: { width: 600, height: 800 },
  shapes: new Map([1, 2, 4].map(page => [page, page === 4 ? { width: 800, height: 600 } : { width: 600, height: 800 }])),
  pages: new Map([1, 2].flatMap((page): [number, DocumentPage][] => {
    const made = drawSamplePage(page, 1040, 1387);
    return made.kind === "decoded" ? [[page, { kind: "picture", pixels: made.image, size: { width: 600, height: 800 } }]] : [];
  })),
  thumbnails: new Map(Array.from({ length: 12 }, (_, at) => at + 1).flatMap((page): [number, DecodedImage][] => {
    const made = page === 4 ? drawSamplePage(4, 144, 108) : drawSamplePage(page, 144, 192);
    return made.kind === "decoded" ? [[page, made.image]] : [];
  })),
  failure: undefined,
};
const LOCKED_PAGES: DocumentPagesController = { count: undefined, shape: undefined, shapes: new Map(), pages: new Map(), thumbnails: new Map(), failure: "locked" };
const DRAWN_PAGES = fake(useQuickLookPages, item => item.name === LOCKED ? LOCKED_PAGES : drawnPages());
const WAITING: QuickLookPictureController = { picture: undefined, failure: undefined };

/** In place of the reading of a file: the sample's result, `delay` ms after the item is shown. */
function useDelayedPicture(item: QuickLookItem, delay: number): QuickLookPictureController {
  const [isReady, setIsReady] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setIsReady(true), delay);
    return () => clearTimeout(timer);
  }, []);
  return isReady ? sampleOf(item.id)?.result ?? WAITING : WAITING;
}

//
// Props.
//

interface BrowserProps {
  readonly look: QuickLookLook;
  readonly selected: string;
  readonly testID: string;
  readonly onSelect: (id: string) => void;
}

interface SteppingProps {
  readonly look: QuickLookLook;
}

interface StillProps {
  readonly look: QuickLookLook;
  /** The sample shown. */
  readonly name: string;
  readonly isWaiting?: boolean;
  readonly hasThumbnails?: boolean;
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

// The round's first iteration of a PDF's pages, drawn here only to compare with (T102).
const Halves = tiwi(Row)`
  w-full
  h-full
  gap-6
  p-6
`;

const Half = tiwi(Column)`
  relative
  h-full
  items-center
  gap-3

  ${{
    is: {
      before: "w-[560px]",
      now: "flex-1",
    },
  }}
`;

const Caption = tiwi.text`
  text-sm
  text-secondary
`;

const Place = tiwi(Column)`
  relative
  w-full
  flex-1
  min-h-0
`;

const FirstPanel = tiwi(Column)`
  w-full
  flex-1
  min-h-0
  mb-4
  rounded-window
  corner-continuous
  overflow-hidden
  bg-material
  ring-[0.5px]
  ring-line-2
`;

const FirstBar = tiwi(Row)`
  shrink-0
  items-center
  justify-between
  h-[38px]
  px-[13px]
`;

const FirstPages = tiwi.scroll`
  flex-1
  min-h-0
  mx-2
  mb-2
  rounded-window-card
  corner-continuous
  bg-surface-3
`;

const FirstColumn = tiwi(Column)`
  gap-3
  p-3
`;

//
// Component.
//

const Browser: FC<BrowserProps> = props => {
  const { look, selected, testID, onSelect } = props;
  const [isLooking, setIsLooking] = useState(true);
  const [areThumbnailsShown, setAreThumbnailsShown] = useState(areThumbnailsKept);
  const files = useMemo(() => samples().map(({ item }) => ({ id: item.id, title: item.name, icon: item.kind.startsWith("image/") ? image : fileText })), []);
  const at = samples().findIndex(({ item }) => item.id === selected);
  const shown = samples()[at];
  useCommandHandler(ShowQuickLook, () => setIsLooking(!isLooking), { isEnabled: shown !== undefined });

  return (
    <>
      <Pane>
        <List label="Files" items={files} selected={[selected]} testID={`${testID}-list`} onSelectionChange={ids => onSelect(ids[0] ?? selected)} shouldAutoFocus />
      </Pane>
      {isLooking && shown ? (
        <QuickLook
          item={shown.item}
          look={look}
          areThumbnailsShown={areThumbnailsShown}
          testID={`${testID}-panel`}
          onStep={by => onSelect(samples()[at + by]?.item.id ?? selected)}
          onOpen={() => {}}
          onThumbnailsChange={areShown => {
            areThumbnailsKept = areShown;
            setAreThumbnailsShown(areShown);
          }}
          onClose={() => setIsLooking(false)}
        />
      ) : undefined}
    </>
  );
};

const Stepping: FC<SteppingProps> = props => {
  const { look } = props;
  const registry = useCommandRegistry(KEYMAP);
  const [selected, setSelected] = useState(samples()[0]!.item.id);
  const [delay, setDelay] = useState("600");

  return (
    <CommandWindow registry={registry}>
      <Room>
        <Controls role="group" aria-label="Try it">
          <Note>Press a file, then the arrows. Space shows and dismisses the panel, Escape dismisses it. The file’s own picture comes after:</Note>
          <SegmentedControl label="Delay" options={DELAYS} value={delay} onChange={setDelay} testID="ql-delay" />
        </Controls>
        <Fakes fakes={[PAGES, fake(useQuickLookPicture, item => useDelayedPicture(item, Number(delay)))]}>
          <CommandScope name="files">
            <Browser look={look} selected={selected} testID="ql" onSelect={setSelected} />
          </CommandScope>
        </Fakes>
      </Room>
    </CommandWindow>
  );
};

const Still: FC<StillProps> = props => {
  const { look, name, isWaiting, hasThumbnails } = props;
  const registry = useCommandRegistry(KEYMAP);

  return (
    <CommandWindow registry={registry}>
      <Room>
        <Fakes fakes={[DRAWN_PAGES, fake(useQuickLookPicture, item => isWaiting ? WAITING : sampleOf(item.id)?.result ?? WAITING)]}>
          <QuickLook item={sampleOf(name)!.item} look={look} areThumbnailsShown={hasThumbnails} testID="ql" onStep={() => {}} onOpen={() => {}} onThumbnailsChange={() => {}} onClose={() => {}} />
        </Fakes>
      </Room>
    </CommandWindow>
  );
};

const FirstIteration: FC = () => (
  <FirstPanel role="none">
    <FirstBar role="none">
      <WindowControl kind="close" label="Close" onPress={() => {}} />
      <WindowTitle title="Garden plan.pdf" />
      <Caption>Page 1 of 12</Caption>
    </FirstBar>
    <FirstPages role="group" aria-label="Pages, before">
      <FirstColumn role="none">
        {[...drawnPages().pages.values()].map((page, at) => page.kind === "picture" ? (
          <Image key={at} source={{ pixels: page.pixels }} fit="contain" isDecorative style={{ w: 520, h: 693 }} />
        ) : undefined)}
      </FirstColumn>
    </FirstPages>
  </FirstPanel>
);

const BeforeAndNow: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [areThumbnailsShown, setAreThumbnailsShown] = useState(true);

  return (
    <CommandWindow registry={registry}>
      <Halves role="none">
        <Half $is="before" role="none">
          <Caption>Before</Caption>
          <FirstIteration />
        </Half>
        <Half $is="now" role="none">
          <Caption>Now</Caption>
          <Place role="none">
            <Fakes fakes={[PAGES]}>
              <QuickLook
                item={sampleOf("Garden plan.pdf")!.item}
                look="inset"
                areThumbnailsShown={areThumbnailsShown}
                testID="ql-now"
                onStep={() => {}}
                onThumbnailsChange={setAreThumbnailsShown}
                onClose={() => {}}
              />
            </Fakes>
          </Place>
        </Half>
      </Halves>
    </CommandWindow>
  );
};

//
// Entries.
//

const settings = { group: GROUP, size: SIZE, padding: 0 };

export const FlushBrowse = entry("Picture to the Edges: Over a List", () => <Preview><Stepping look="flush" /></Preview>, { ...settings, moving: true, keywords: ["preview"] });
export const FlushWaiting = entry("Picture to the Edges: Waiting", () => <Preview><Still look="flush" name="Lake at dusk.jpg" isWaiting /></Preview>, { ...settings, moving: ["ql-loading"] });
export const FlushLandscape = entry("Picture to the Edges: Landscape", () => <Preview><Still look="flush" name="Lake at dusk.jpg" /></Preview>, settings);
export const FlushPortrait = entry("Picture to the Edges: Portrait", () => <Preview><Still look="flush" name="Coastal trail.jpg" /></Preview>, settings);
export const FlushTall = entry("Picture to the Edges: Very Tall", () => <Preview><Still look="flush" name="Bell tower.png" /></Preview>, settings);
export const FlushWide = entry("Picture to the Edges: Very Wide", () => <Preview><Still look="flush" name="Desert hills.png" /></Preview>, settings);
export const FlushSmall = entry("Picture to the Edges: Small", () => <Preview><Still look="flush" name="Small stamp.png" /></Preview>, settings);
export const FlushDamaged = entry("Picture to the Edges: Damaged", () => <Preview><Still look="flush" name="Damaged.jpg" /></Preview>, settings);
export const InsetBrowse = entry("Picture in a Panel: Over a List", () => <Preview><Stepping look="inset" /></Preview>, { ...settings, moving: true, keywords: ["preview"] });
export const InsetWaiting = entry("Picture in a Panel: Waiting", () => <Preview><Still look="inset" name="Lake at dusk.jpg" isWaiting /></Preview>, { ...settings, moving: ["ql-loading"] });
export const InsetLandscape = entry("Picture in a Panel: Landscape", () => <Preview><Still look="inset" name="Lake at dusk.jpg" /></Preview>, settings);
export const InsetPortrait = entry("Picture in a Panel: Portrait", () => <Preview><Still look="inset" name="Coastal trail.jpg" /></Preview>, settings);
export const InsetTall = entry("Picture in a Panel: Very Tall", () => <Preview><Still look="inset" name="Bell tower.png" /></Preview>, settings);
export const InsetWide = entry("Picture in a Panel: Very Wide", () => <Preview><Still look="inset" name="Desert hills.png" /></Preview>, settings);
export const InsetSmall = entry("Picture in a Panel: Small", () => <Preview><Still look="inset" name="Small stamp.png" /></Preview>, settings);
export const InsetDamaged = entry("Picture in a Panel: Damaged", () => <Preview><Still look="inset" name="Damaged.jpg" /></Preview>, settings);
export const FlushPages = entry("Picture to the Edges: PDF", () => <Preview><Still look="flush" name="Garden plan.pdf" /></Preview>, { ...settings, keywords: ["pages", "document"] });
export const FlushThumbnails = entry("Picture to the Edges: PDF with Thumbnails", () => <Preview><Still look="flush" name="Garden plan.pdf" hasThumbnails /></Preview>, { ...settings, keywords: ["pages", "document"] });
export const FlushLocked = entry("Picture to the Edges: Locked PDF", () => <Preview><Still look="flush" name={LOCKED} /></Preview>, settings);
export const InsetPages = entry("Picture in a Panel: PDF", () => <Preview><Still look="inset" name="Garden plan.pdf" /></Preview>, { ...settings, keywords: ["pages", "document"] });
export const InsetThumbnails = entry("Picture in a Panel: PDF with Thumbnails", () => <Preview><Still look="inset" name="Garden plan.pdf" hasThumbnails /></Preview>, { ...settings, keywords: ["pages", "document"] });
// The room between the bars of a file chooser at its smallest, 680 by 360 points (T2324).
export const LittleRoom = entry("Picture in a Panel: Little Room", () => <Preview><Still look="inset" name="Garden plan.pdf" hasThumbnails /></Preview>, { ...settings, size: [508, 264], keywords: ["pages", "document"] });
export const PagesCompared = entry("PDF: Before and Now", () => <Preview><BeforeAndNow /></Preview>, { ...settings, size: [1340, 660], moving: true, keywords: ["pages", "document"] });
