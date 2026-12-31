// The dock on the canvas (T780, T774): the bar as it ships, over made-up apps, a made-up folder and a
// wallpaper. The apps' windows, the press and the room it keeps are the compositor's, and not here.
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Button, Preview, Row } from "@rouge-kit/components";
import { addKeyListener, fake, Fakes, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "../../../../kit/packages/components/canvas/approvedIcons.ts";
import { paintedPicture, type Scene } from "../../../../kit/apps/prototypes/dock/painted-pictures.ts";
import { WallpaperField } from "../../../../kit/apps/prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../../../kit/apps/prototypes/materials/wallpaper-tint.ts";
import { DockBar } from "./dockBar.tsx";
import { surfaceHeight, type DockSize } from "./dockGeometry.ts";
import type { DockApp, DockCondition, DockWindow } from "./dockRow.ts";
import { fileKind } from "./fileKind.ts";
import type { ShownFolder } from "./folderContents.ts";
import { folderPlace } from "./openFolderItem.ts";
import type { FolderView } from "./tables.ts";
import { useDockApps } from "./useDockApps.ts";
import { useDockFolders, type DockFolder } from "./useDockFolders.ts";
import { useDockKeys } from "./useDockKeys.ts";
import { useWindowStandIn } from "./useWindowStandIn.ts";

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

/** More than the screen's width holds at the size that was chosen. */
const MANY: readonly DockApp[] = [0, 1, 2].flatMap(time => USUAL.map(each => ({ ...each, id: `${each.id}-${time}` })));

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

/** The dock to try (T2747): narrow enough to be seen whole at 100%, with room over it for a folder's card. */
const TRY_WIDTH = 880, TRY_ROOM = 420;
// (Not parts of the system, so that one with no window has Quit in its menu.)
const TRY_APPS: readonly DockApp[] = [
  app("Files", "running"), app("Browser", "running"), app("Mail"), app("Messages", "running"), app("Notes"), app("Music"),
].map(each => ({ ...each, isSystem: false }));
const TRY_WINDOWS: readonly DockWindow[] = [
  { window: 1, name: "Boat trip.jpg", icon: approvedIconFile("Photos"), picture: [300, 200], isComing: false },
  { window: 2, name: "Trip to Lisbon", icon: approvedIconFile("Notes"), picture: undefined, isComing: false },
];
/** What the compositor would draw for the first. */
const TRY_PICTURE = paintedPicture("boat");

const NO_FOLDER: readonly DockFolder[] = [];
const NO_WINDOW: readonly DockWindow[] = [];

//
// Props.
//

interface ShownProps {
  readonly apps: readonly DockApp[];
  readonly minimized?: readonly DockWindow[];
  readonly size: DockSize;
  readonly folders?: readonly DockFolder[];
  /** The room over the dock, for a card that is open in it. */
  readonly room?: number;
  readonly width?: number;
}

interface TryItProps {
  readonly onStartOver: () => void;
}

//
// Style.
//

const Tools = tiwi(Row)`
  absolute
  gap-2
`;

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
  const height = surfaceHeight(size) + room;
  const nothing = () => {};

  return (
    <Fakes
      fakes={[
        ...approvedIconFakes(),
        fake(useDockApps, () => ({ apps, minimized, movingApp: undefined, onLauncher: nothing, onPress: nothing, onAsk: nothing, onBring: nothing, onMove: nothing, onKeep: nothing, onDismiss: nothing, onQuit: nothing, onForceQuit: nothing })),
        fake(useDockFolders, () => ({ folders, onOpenItem: nothing, onOpenFolder: nothing, onView: nothing, onRemove: nothing })),
      ]}
    >
      <Screen role="none" style={{ w: width, h: height }}>
        <Wallpaper role="none" style={{ abs: [0, height - AREA] }}><WallpaperField wallpaper={WALLPAPERS.warm} w={width} h={AREA} /></Wallpaper>
        <Bottom role="none" style={{ abs: [0, room], w: width, h: surfaceHeight(size) }}><DockBar size={size} isHiding={false} areFoldersOpen={room > 0} testID="dock" onHide={nothing} /></Bottom>
      </Screen>
    </Fakes>
  );
};

/** The dock over made-up data that answers: what a press opens is marked as running, a window that is pressed
 *  leaves the row, and the keyboard is brought to it by the button (the desktop's key is Control-F3). */
const TryIt: FC<TryItProps> = props => {
  const { onStartOver } = props;
  const { size } = useKnobs({ size: knob<DockSize>("regular", ["regular", "small"]) });
  const [apps, setApps] = useState(TRY_APPS);
  const [minimized, setMinimized] = useState(TRY_WINDOWS);
  const [view, setView] = useState<FolderView>("grid");
  const [hasFolder, setHasFolder] = useState(true);
  const [times, setTimes] = useState<number>();
  const brought = useRef(0);
  const folders = useMemo(() => (hasFolder ? [downloads(holding(FOUR), view)] : NO_FOLDER), [hasFolder, view]);
  const height = surfaceHeight(size) + TRY_ROOM;
  const nothing = () => {};

  const leave = () => setTimes(undefined);
  const bringKeys = () => setTimes(++brought.current);
  const change = (id: string, to: Partial<DockApp>) => setApps(now => now.map(each => (each.id === id ? { ...each, ...to } : each)));

  // Escape is the compositor's on the desktop; a menu or a card that is open takes it first here too.
  useEffect(() => addKeyListener(({ key, ctrl }) => {
    if (key === "Escape") {
      leave();
    } else if (key === "F3" && ctrl) {
      bringKeys();
    }
  }), []);

  return (
    <Fakes
      fakes={[
        ...approvedIconFakes(),
        fake(useDockApps, () => ({
          apps,
          minimized,
          movingApp: undefined,
          onLauncher: leave,
          onPress: ({ id }) => {
            change(id, { condition: "running" });
            leave();
          },
          onAsk: nothing,
          onBring: window => {
            setMinimized(now => now.filter(each => each.window !== window));
            leave();
          },
          onMove: nothing,
          onKeep: ({ id }, isKept) => change(id, { isKept }),
          onDismiss: ({ id }) => change(id, { condition: "closed" }),
          onQuit: ({ id }) => change(id, { condition: "closed" }),
          onForceQuit: ({ id }) => change(id, { condition: "closed" }),
        })),
        fake(useDockFolders, () => ({ folders, onOpenItem: leave, onOpenFolder: leave, onView: (_, to) => setView(to), onRemove: () => setHasFolder(false) })),
        fake(useDockKeys, () => ({ times })),
        fake(useWindowStandIn, window => ({ standIn: window === 1 ? TRY_PICTURE : undefined })),
      ]}
    >
      <Screen role="none" style={{ w: TRY_WIDTH, h: height }}>
        <Wallpaper role="none" style={{ abs: [0, height - AREA] }}><WallpaperField wallpaper={WALLPAPERS.warm} w={TRY_WIDTH} h={AREA} /></Wallpaper>
        <Tools role="none" style={{ abs: [16, 16] }}>
          <Button testID="try-focus" onPress={bringKeys}>Focus the Dock</Button>
          <Button testID="try-again" onPress={onStartOver}>Start Over</Button>
        </Tools>
        <Bottom role="none" style={{ abs: [0, TRY_ROOM], w: TRY_WIDTH, h: surfaceHeight(size) }}><DockBar size={size} isHiding={false} testID="dock" onHide={nothing} /></Bottom>
      </Screen>
    </Fakes>
  );
};

const Trial: FC = () => {
  const [run, setRun] = useState(0);
  return <TryIt key={run} onStartOver={() => setRun(run + 1)} />;
};

/** The pointer held on an app, a folder and both windows, the folder's card open and the keyboard on the first item. */
const Held: FC = () => {
  // The keyboard comes once the items are there, as with the desktop's key.
  const [times, setTimes] = useState<number>();
  useEffect(() => {
    const timer = setTimeout(() => setTimes(1), 300);
    return () => clearTimeout(timer);
  }, []);

  return (
    <Preview forced={Object.fromEntries(["com.rougeos.Browser", "folder-downloads", "window-1", "window-2"].map(id => [`dock-${id}`, ["press"] as const]))}>
      <Fakes
        fakes={[
          fake(useDockKeys, () => ({ times })),
          fake(useWindowStandIn, window => ({ standIn: window === 1 ? TRY_PICTURE : undefined })),
        ]}
      >
        <Shown apps={TRY_APPS} minimized={TRY_WINDOWS} size="regular" folders={[downloads(holding(FOUR))]} room={240} width={TRY_WIDTH} />
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const show = (title: string, apps: readonly DockApp[], size: DockSize = "regular", more: { readonly moving?: true } = {}, minimized = NO_WINDOW) =>
  entry(`The dock: ${title}`, () => <Shown apps={apps} minimized={minimized} size={size} />, { group: GROUP, size: "content", ...more });

export const Try = entry("Dock, pressed (T2747): try it", () => <Trial />, { group: GROUP, size: "content" });
export const Pressed = entry("Dock, pressed (T2747): pressed, focused, folder open", () => <Held />, { group: GROUP, size: "content", moving: ["dock-folder-downloads-card"] });

export const Usual = show("the first apps", USUAL);
export const Small = show("small", USUAL, "small");
export const States = show("each state", STATES, "regular", { moving: true });
export const Empty = show("no app kept", []);
export const Many = show("more than fit", MANY);
export const Minimized = show("two windows minimized", USUAL, "regular", {}, MINIMIZED);

const open = (title: string, shown: ShownFolder<DecodedImage>) =>
  entry(`A folder in the dock: ${title}`, () => <Preview><Shown apps={USUAL} size="regular" folders={[downloads(shown)]} room={460} /></Preview>, {
    group: GROUP, size: "content", moving: ["dock-folder-downloads-card"],
  });

export const WithFolder = entry("The dock: with a folder, and two windows minimized", () => <Shown apps={USUAL} size="regular" folders={[downloads(holding(FOUR), "list")]} minimized={MINIMIZED} />, { group: GROUP, size: "content" });
export const OneFile = open("one file", holding(FOUR.slice(0, 1)));
export const FourFiles = open("four files", holding(FOUR));
export const FortyFiles = open("forty files", holding(FORTY));
export const NoFile = open("nothing in it", holding([]));
export const Unreadable = open("one that cannot be read", { kind: "unreadable" });
