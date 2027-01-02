// The dock on the canvas (T780, T774): the bar as it ships, over made-up apps, a made-up folder and a
// wallpaper. The apps' windows, the press and the room it keeps are the compositor's, and not here.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "../../../../kit/packages/components/canvas/approvedIcons.ts";
import { paintedPicture, type Scene } from "../../../../kit/apps/prototypes/dock/painted-pictures.ts";
import { WallpaperField } from "../../../../kit/apps/prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../../../kit/apps/prototypes/materials/wallpaper-tint.ts";
import { DockBar } from "./dockBar.tsx";
import { surfaceHeight } from "./dockGeometry.ts";
import type { DockApp, DockCondition, DockWindow } from "./dockRow.ts";
import { fileKind } from "./fileKind.ts";
import type { ShownFolder } from "./folderContents.ts";
import { folderPlace } from "./openFolderItem.ts";
import type { FolderView } from "./tables.ts";
import { useDockApps } from "./useDockApps.ts";
import { useDockFolders, type DockFolder } from "./useDockFolders.ts";
import { useDockTrash } from "./useDockTrash.ts";

//
// Constants.
//

const GROUP = "Desktop/Dock";
const WIDTH = 1440, AREA = 872;

const app = (name: ApprovedApp, condition: DockCondition = "closed"): DockApp => ({
  id: `com.rougeos.${name}`,
  name,
  icon: approvedIconFile(name),
  condition,
  isKept: true,
  isSystem: true,
  isInFront: false,
  state: undefined,
  windows: [],
});

const USUAL: readonly DockApp[] = [
  app("Files", "running"), app("Browser", "running"), app("Mail"), app("Messages", "running"), app("Calendar"), app("Notes"),
  app("Photos"), app("Music", "running"), app("Videos"), app("Terminal"), app("Settings"),
];

/** An app with no icon among them, as another maker's may be. */
const NO_ICON: DockApp = { ...app("Files", "running"), id: "org.example.Chess", name: "Chess", icon: undefined, isKept: false, isSystem: false };

const STATES: readonly DockApp[] = [app("Files"), app("Browser", "running"), app("Mail", "starting"), app("Messages", "late"), app("Notes", "stuck"), app("Music", "ended"), NO_ICON];

const MINIMIZED: readonly DockWindow[] = [
  { window: 1, name: "Trip to Lisbon", icon: approvedIconFile("Notes"), picture: undefined, isComing: false },
  { window: 2, name: "Chess", icon: undefined, picture: undefined, isComing: false },
];

/** This many apps, the first ones over again. */
const many = (count: number): readonly DockApp[] =>
  Array.from({ length: count }, (_, i) => ({ ...USUAL[i % USUAL.length]!, id: `${USUAL[i % USUAL.length]!.id}-${i}` }));

const minimizedOf = (count: number): readonly DockWindow[] =>
  Array.from({ length: count }, (_, i) => ({ ...MINIMIZED[i % MINIMIZED.length]!, window: i + 1 }));

const downloads = (shown: ShownFolder<DecodedImage>, view: FolderView = "grid"): DockFolder => {
  const contents = { now: () => shown, subscribe: () => () => {}, setSide: () => {}, setIsOpen: () => {}, end: () => {} };
  return { id: "downloads", word: "downloads", view, place: folderPlace("Downloads"), contents };
};

const holding = (files: readonly (readonly [string, Scene?])[], count = files.length): ShownFolder<DecodedImage> => ({
  kind: "read",
  count,
  items: files.map(([label, scene], i) => ({ id: `${i}`, label, name: label, kind: fileKind(label), picture: scene && paintedPicture(scene) })),
});

const FOUR = [["Boat trip 014.jpg", "boat"], ["Invoice 2026-118.pdf"], ["Rental agreement, signed copy.pdf"], ["Concert poster.png", "poster"]] as const;

const FORTY = [
  ...FOUR, ["Recipe cards.zip"], ["Harbor at night.png", "night"], ["Budget 2027.xlsx"], ["Garden in May.jpg", "garden"], ["Interview.m4a"], ["Harbor walk.mp4"],
  ["Plans for the summer.pptx"], ["A name that is so long that it is cut in its middle, version 3.pdf"],
  ...Array.from({ length: 28 }, (_, i) => [`Photo ${i + 1}.jpg`, (["garden", "night", "boat", "poster"] as const)[i % 4]] as const),
] as const;

const NO_FOLDER: readonly DockFolder[] = [];
const NO_WINDOW: readonly DockWindow[] = [];

//
// Props.
//

interface ShownProps {
  readonly apps: readonly DockApp[];
  readonly minimized?: readonly DockWindow[];
  readonly size: number;
  readonly folders?: readonly DockFolder[];
  /** The room over the dock, for a card that is open in it. */
  readonly room?: number;
  readonly width?: number;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

/** As tall as the screen under the menu bar: its lower end is what the dock stands on. */
const Wallpaper = tiwi.view`
  absolute
`;

const Bottom = tiwi.view`
  absolute
`;

//
// Component.
//

const Shown: FC<ShownProps> = props => {
  const { apps, minimized = NO_WINDOW, size, folders = NO_FOLDER, room = 0, width = WIDTH } = props;
  const height = surfaceHeight() + room;
  const nothing = () => {};

  return (
    <Fakes
      fakes={[
        ...approvedIconFakes(),
        fake(useDockApps, () => ({ apps, minimized, movingApp: undefined, onLauncher: nothing, onPress: nothing, onAsk: nothing, onBring: nothing, onMove: nothing, onKeep: nothing, onDismiss: nothing, onQuit: nothing, onForceQuit: nothing })),
        fake(useDockFolders, () => ({ folders, onOpenItem: nothing, onOpenFolder: nothing, onView: nothing, onRemove: nothing })),
        fake(useDockTrash, () => ({ trash: undefined, onOpenTrash: nothing, onEmptyTrash: nothing })),
      ]}
    >
      <Screen role="none" style={{ w: width, h: height }}>
        <Wallpaper role="none" style={{ abs: [0, height - AREA] }}><WallpaperField wallpaper={WALLPAPERS.warm} w={width} h={AREA} /></Wallpaper>
        <Bottom role="none" style={{ abs: [0, room], w: width, h: surfaceHeight() }}><DockBar size={size} isHiding={false} areFoldersOpen={room > 0} testID="dock" onHide={nothing} onTile={nothing} /></Bottom>
      </Screen>
    </Fakes>
  );
};

//
// Entries.
//

const show = (title: string, apps: readonly DockApp[], size = 48, more: { readonly moving?: true } = {}, minimized = NO_WINDOW) =>
  entry(`The dock: ${title}`, () => <Shown apps={apps} minimized={minimized} size={size} />, { group: GROUP, size: "content", ...more });

export const Usual = show("the first apps", USUAL);
export const Smallest = show("the smallest size", USUAL, 32);
export const Largest = show("the largest size", USUAL, 72);
export const States = show("each state", STATES, 48, { moving: true });
export const Empty = show("no app kept", []);
export const Many = show("more than fit", many(33));
export const Minimized = show("two windows minimized", USUAL, 48, {}, MINIMIZED);

const open = (title: string, shown: ShownFolder<DecodedImage>) =>
  entry(`A folder in the dock: ${title}`, () => <Preview><Shown apps={USUAL} size={48} folders={[downloads(shown)]} room={460} /></Preview>, {
    group: GROUP, size: "content", moving: ["dock-folder-downloads-card"],
  });

export const WithFolder = entry("The dock: with a folder, and two windows minimized", () => <Shown apps={USUAL} size={48} folders={[downloads(holding(FOUR), "list")]} minimized={MINIMIZED} />, { group: GROUP, size: "content" });
export const OneFile = open("one file", holding(FOUR.slice(0, 1)));
export const FourFiles = open("four files", holding(FOUR));
export const FortyFiles = open("forty files", holding(FORTY));
const crowd = (items: number, apps: number, folders: number, width: number) =>
  entry(`The dock: ${items} items, ${width} wide`, () => (
    <Shown apps={many(apps)} minimized={minimizedOf(items - apps - folders)} size={48} width={width}
      folders={(["downloads", "documents", "projects"] as const).slice(0, folders).map(word => ({ ...downloads(holding(FOUR)), id: word, word }))} />
  ), { group: GROUP, size: "content" });

export const Fifteen1280 = crowd(15, 11, 1, 1280);
export const Fifteen1440 = crowd(15, 11, 1, 1440);
export const TwentyFive1280 = crowd(25, 18, 2, 1280);
export const TwentyFive1440 = crowd(25, 18, 2, 1440);
export const Forty1280 = crowd(40, 28, 3, 1280);
export const Forty1440 = crowd(40, 28, 3, 1440);
export const NoFile = open("nothing in it", holding([]));
export const Unreadable = open("one that cannot be read", { kind: "unreadable" });
