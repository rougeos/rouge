// The desktop shell prototype: a simulated desktop holding the Files and Messages prototypes as
// windows, in one of two layouts put to the owner (Q149 (b) and (c)):
// - `bar-and-dock`: a global menu bar at the top with the focused app's menus, the status and
//   the clock, and a dock of the running apps at the bottom; window controls at the top start.
// - `taskbar`: each app's menus in a row under its title bar, a taskbar at the bottom with the
//   apps, the status and the clock; window controls at the top end.
// One window is focused at a time: a press on an unfocused window focuses it and brings it to the
// front (that press does nothing else, as the first click on a Mac window), a press on the
// desktop's background focuses none, and the dock and the taskbar focus an app's window. Nothing
// moves or resizes: window management is another piece of work. Nothing changes on hover; the
// focused app shows by state (the menu bar's app name, the taskbar's selected button, the
// windows' active frames), with no motion.
//
// Values that are ours, to judge in the canvas: the menu bar 28 pt on the material
// (bg-material with backdrop-material, T061) with a hairline under it; menu titles 24 pt tall, 8 pt sides,
// radius 6, the open one on fill-2; the dock's tiles 48 pt, radius 12, 6 pt apart in a 6 pt inset
// on the same material, radius 18, 8 pt above the screen's edge, a 4 pt dot under a running app;
// the taskbar 44 pt with a hairline over it, its buttons 32 pt, radius 8, the focused one on
// fill-2; the in-window menu row 28 pt. The menus' rows are the library's one menu size (24 pt).
import { createContext, useContext, useEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { batteryFull, bellOff, folder, layoutGrid, messageCircle, slidersHorizontal, volume2, wifi } from "@rouge-kit/icons";
import { CommandMenuBar, Icon, MenuBar, Pressable, Text, type IconProps } from "@rouge-kit/components";
import { useCommandRegistry, type CommandRegistry } from "@rouge-kit/commands";
import { FILES_KEYMAP, FILES_MENUS } from "../files/commands.ts";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import { MENUS, type AppId, type AppMenu } from "./menus.ts";
import { strings } from "./strings.ts";
import type { BarFrame } from "./screen-corners.ts";
import { useBarRoom, type BarMiddle, type BarRoom } from "./useBarRoom.ts";
import { Frost } from "../frost.ts";

//
// Types.
//

export type DesktopLayout = "bar-and-dock" | "taskbar";

//
// Constants.
//

const APPS: AppId[] = ["files", "messages"];
const ICON: Record<AppId, IconProps["icon"]> = { files: folder, messages: messageCircle };

/** The crop's motion as proposed (T225, after the owner's "I want a softer end for the curve of
 *  the movement, and I want the control under to be revealed with a zoom + fade in"). PROVISIONAL:
 *  the curve stands until the system's standard curves are set (T291). A critically damped
 *  spring of 0.45 s: the edge leaves at once and eases into rest, its steps shrinking to nothing
 *  (95% of the way at 0.34 s, the last half point at 0.68 s); the content from 96%, 60 ms behind. */
export const CROP_MOTION: DesktopCropMotion = { edge: [0.45, 0], zoomFrom: 0.96, revealDelay: 60 };

// On the black bar, the menu titles and the status take the dark appearance's inks: primary
// (white at 90%), the open title on fill-2 (white at 12%).
const OnBlack = createContext(false);

/** The status items before the clock, in their order: the first gives way first (T606). */
const STATUS_ITEMS = [
  { icon: wifi, name: strings.wifi },
  { icon: volume2, name: strings.volume },
  { icon: batteryFull, name: strings.battery },
] as const;

//
// Props.
//

interface MenuTitleProps {
  readonly label: string;
  readonly isBold?: boolean;
}

interface MenuTitlesProps {
  readonly app: AppId;
  readonly menus: AppMenu[];
  /** The app's commands, when it declares its menus with them (Files): its menu bar is drawn
   *  from them, as the shell will draw an app's published menus (D80). */
  readonly commands: CommandRegistry | undefined;
  /** Where the titles go around the bar's taken middle (T606); undefined for a row with no gap. */
  readonly room: BarRoom | undefined;
  readonly testID: string;
  readonly defaultOpen?: string;
  readonly onAction: (action: string) => void;
}

interface StatusProps {
  readonly clock: DesktopClock | undefined;
  readonly controlCenter: DesktopControlCenter | undefined;
  readonly end?: ReactNode;
  /** The bar's room when its middle is taken (T606); undefined for all the items. */
  readonly room: BarRoom | undefined;
  readonly testID: string;
}

interface CropColumnProps {
  readonly crop: DesktopCrop;
  readonly top: number;
  readonly testID: string;
}

interface AppButtonProps {
  readonly app: AppId;
  readonly kind: "dock" | "taskbar";
  readonly isFocused: boolean;
  readonly onPress: () => void;
}

/** The clock as a control that opens a panel (T203, the notification center): whether the panel
 *  is open, whether Do Not Disturb is on (its glyph before the clock), and the press. */
export interface DesktopClock {
  readonly isOpen: boolean;
  readonly isDoNotDisturb: boolean;
  /** The clock's control, for the focus to go back to when its panel closes (T225). */
  readonly focusRef?: RefObject<HostNode | null>;
  readonly onPress: () => void;
}

/** The Control Center's item in the bar (T193's option 2, the owner's choice of 2026-12-21): an
 *  icon before the clock that opens the same column as the clock, on its controls (T203). */
export interface DesktopControlCenter {
  readonly isOpen: boolean;
  readonly focusRef?: RefObject<HostNode | null>;
  readonly onPress: () => void;
}

/** How the crop moves (T225): the edge on a spring drawn by the renderer, and the panel's content
 *  revealed by a zoom and a fade, a little behind the edge, and taken back the same way. */
export interface DesktopCropMotion {
  /** The edge's spring, [seconds, bounce]. */
  readonly edge: [number, number];
  /** The content's scale when hidden (0.96: it grows to full as it fades in). */
  readonly zoomFrom: number;
  /** How long after the edge starts the content starts to appear, in milliseconds. */
  readonly revealDelay: number;
  /** The edge's spring when closing; the edge's own when absent (T291: the standard motion's
   *  Move is shorter on the way back). */
  readonly edgeOut?: [number, number];
  /** The content's spring as it is revealed, and as it is hidden; the edge's when absent (T291:
   *  the standard motion's Appear). */
  readonly reveal?: [number, number];
  readonly revealOut?: [number, number];
}

/** With the black bar (T133): the desktop's rounded area cropped from its end to show a panel on
 *  the black beside it (T225). The area's end edge moves in; nothing inside it moves. */
export interface DesktopCrop {
  /** The panel's width: how far the area's end edge moves in when open, in points. */
  readonly width: number;
  readonly isOpen: boolean;
  /** The screen's size: the area's contents keep the full width, so that they stay in place. */
  readonly screenWidth: number;
  readonly screenHeight: number;
  /** The radius of the cropped edge's two corners. */
  readonly edgeRadius: number;
  /** The edge's and the content's motion; undefined for none (everything lands at once). */
  readonly motion: DesktopCropMotion | undefined;
  /** The dock centers itself in what remains of the area; otherwise it stays, cropped if it reaches. */
  readonly isDockRecentered: boolean;
  /** Drawn on the black beside the area, under the bar: mounted while open, and while closing
   *  until the edge has covered it. */
  readonly panel: ReactNode;
  /** While open, a press anywhere on the area: on the wallpaper, a window or the dock. The press
   *  goes to nothing under it (the owner, 2026-12-21: "Escape and click anywhere on desktop
   *  closes: yes (doesn't give the click to an app)"); the panel closes. */
  readonly onDesktopPress: () => void;
}

export interface DesktopProps {
  readonly layout?: DesktopLayout;
  /** The app focused when the desktop opens (null: none). Default: Messages, in front. */
  readonly initialFocus?: AppId | null;
  /** Previews only: this menu of the focused app (by title) open in the global menu bar. */
  readonly openMenu?: string;
  /** Previews only: the focused app's window alone. */
  readonly showsFocusedOnly?: boolean;
  /** The menu bar's frame on a screen with rounded corners (T133, screen-corners.ts); without
   *  it, the bar as today. */
  readonly barFrame?: BarFrame;
  /** With a frame: the middle of the bar, taken by a camera housing and what sits beside it (T606).
   *  The menus that do not fit before it go on after it, and the status items give way first. */
  readonly barMiddle?: BarMiddle;
  /** Previews only: an app's name and menus in the bar, in place of the focused window's (T606). */
  readonly barApp?: { readonly name: string; readonly menus: AppMenu[] };
  /** Drawn at the dock's start, before the apps (the app grid's Apps button, T204). */
  readonly dockStart?: ReactNode;
  /** Previews only: false draws no dock, as a dock that hides itself is while hidden (T219). */
  readonly hasDock?: boolean;
  /** Previews only: false draws no windows, for a preview that shows only the bar (a strip of
   *  the screen's top, T313); the bar keeps the focused app's menus. */
  readonly hasWindows?: boolean;
  /** Previews only: an item drawn after the clock, at the bar's end (the launcher's search item, T143). */
  readonly statusEnd?: ReactNode;
  /** The clock opens a panel (T203); without it, the clock is text, as before. */
  readonly clock?: DesktopClock;
  /** An item before the clock that opens the column on its controls (T193, T203); none without it. */
  readonly controlCenter?: DesktopControlCenter;
  /** With the black bar: the area cropped for a panel on the black (T225); without it, as before. */
  readonly crop?: DesktopCrop;
  /** With the black bar: a wallpaper of the caller's in place of the gradient, under everything in
   *  the area, as tall as the whole screen and held at its top (the lock screen prototype's
   *  person's own, T310). */
  readonly wallpaper?: ReactNode;
  /** With the black bar: the area drawn up over the bar, to the screen's top (T310: the lock
   *  screen is the whole screen, and at sign-in "the black bar and rounded corner come down as a
   *  crop on the wallpaper"). A change moves the area's top edge on `barMotion`; the wallpaper stays. */
  readonly isBarHidden?: boolean;
  /** The windows' scale (T310: at sign-in over the person's own wallpaper the windows zoom as the
   *  whole desktop does over the gold, while the wallpaper and the bar stay). It moves on `barMotion`. */
  readonly windowsScale?: number;
  /** The move of `isBarHidden` and `windowsScale`: a length in seconds and a cubic Bézier. */
  readonly barMotion?: { readonly d: number; readonly e: readonly [number, number, number, number] };
  readonly testID?: string;
}

//
// Style.
//

const Screen = tiwi.view`
  w-full
  h-full
  flex
  flex-col

  ${{
    black: {
      no: `
        bg-linear-to-br
        from-[#3d4a5c]
        via-[#5b4a6b]
        to-[#8a6a52]
      `,
      yes: "bg-black",
    },
  }}
`;

// With the black bar (T133, screen-corners.ts), the wallpaper, the windows and the dock in an
// area of their own under it, its corners rounded (the radius in style).
const RoundedArea = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  overflow-hidden
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

// The area's contents at the screen's full width, whatever the area's own (T225): a crop clips
// them and moves none of them.
const AreaContent = tiwi.view`
  flex
  flex-col
  grow
  shrink-0
  min-h-0
`;

// The panel on the black beside a cropped area (T225), behind the area.
const CropPanel = tiwi.view`
  absolute
`;

// What the panel shows, revealed by a zoom and a fade (the values in style, they follow the crop's
// motion), growing from its top, under the bar.
const CropReveal = tiwi.view`
  w-full
  h-full
`;

// Over the cropped area while the panel is open: a press anywhere on the area closes the panel
// and goes to nothing under it.
const CropShield = tiwi.view`
  absolute
  inset-0
`;

// A caller's wallpaper, under everything in the area, held at the screen's top.
const WallpaperLayer = tiwi.view`
  absolute
  left-0
  right-0
`;

const Background = tiwi.view`
  absolute
  inset-0
`;

const Area = tiwi.view`
  relative
  grow
  min-h-0
`;

// Where each window sits, per layout (fixed: nothing moves).
const Place = tiwi.view`
  absolute

  ${{
    at: {
      "files-bar-and-dock": `
        left-[48px]
        top-[56px]
      `,
      "messages-bar-and-dock": `
        left-[600px]
        top-[212px]
      `,
      "files-taskbar": `
        left-[48px]
        top-[32px]
      `,
      "messages-taskbar": `
        left-[600px]
        top-[184px]
      `,
      // A window shown alone under an open menu-bar menu (a preview): clear of the menu, which
      // would otherwise lie over the window's controls and be measured in their place by the
      // picture checks (a snapshot's tree does not say what an overlay covers).
      "files-alone": `
        left-[264px]
        top-[56px]
      `,
      "messages-alone": `
        left-[600px]
        top-[212px]
      `,
    },
  }}
`;

// An unfocused window's cover: it takes the first press, which focuses the window.
const Cover = tiwi.view`
  absolute
  inset-0
`;

const MenuTitleBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  px-2
  rounded-md
  corner-continuous

  ${{
    look: {
      plain: `
        active:bg-fill-2
        open:bg-fill-2
      `,
      black: `
        active:bg-white/12
        open:bg-white/12
      `,
    },
  }}
`;

// The global menu bar: the focused app's name and menus at the start, the status at the end.
// With a frame (T133, screen-corners.ts): its height, padding and look from the frame; floating, a
// hairline all round (line-2, as a window's edge); black, a band in the dark appearance's ink.
const TopBar = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  h-7
  px-2
  gap-0.5

  ${{
    look: {
      plain: `
        bg-material
        backdrop-material
        border-b-hairline
        border-line-1
      `,
      strip: `
        bg-material
        backdrop-material
        border-hairline
        border-line-2
        corner-continuous
      `,
      black: `
        bg-black
        text-white/90
      `,
    },
  }}
`;

// A title's place when the bar's middle is taken: the space before it is in style.
const TitlePlace = tiwi.view`
  flex
  flex-row
  shrink-0
`;

const AppName = tiwi.view`
  flex
  flex-row
  items-center
  h-6
  px-2
`;

const Spacer = tiwi.view`
  grow
`;

const StatusRow = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  gap-3
  px-2

  ${{
    ink: {
      plain: "text-primary",
      black: "text-white/90",
    },
  }}
`;

// The menu row in a window, under its title bar.
const WindowMenus = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  h-7
  px-2
  gap-0.5
`;

const DockRow = tiwi.view`
  flex
  flex-row
  justify-center
  shrink-0
  pb-2
`;

const DockBox = tiwi.view`
  flex
  flex-row
  items-end
  gap-1.5
  p-1.5
  rounded-[18px]
  corner-continuous
  bg-material
  border-hairline
  border-line-1

  ${{
    frosted: "backdrop-material",
  }}
`;

const DockItem = tiwi.view`
  flex
  flex-col
  items-center
  gap-1
`;

const Tile = tiwi(Pressable)`
  flex
  items-center
  justify-center
  size-12
  rounded-xl
  corner-continuous
  text-white

  ${{
    app: {
      files: `
        bg-[#3b82c4]
        active:bg-[#2f6a9f]
      `,
      messages: `
        bg-[#3faa5a]
        active:bg-[#338a49]
      `,
    },
  }}
`;

const Dot = tiwi.view`
  size-1
  rounded-full

  ${{
    on: "bg-inverse",
  }}
`;

const TaskBar = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  h-11
  px-2
  gap-1
  bg-material
  backdrop-material
  border-t-hairline
  border-line-1
`;

const TaskButton = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-8
  px-3
  gap-2
  rounded-lg
  corner-continuous
  text-primary
  active:bg-fill-3

  ${{
    focused: "bg-fill-2",
  }}
`;

const TaskIcon = tiwi.view`
  flex
  items-center
  justify-center
  size-5
  rounded-md
  corner-continuous
  text-white

  ${{
    app: {
      files: "bg-[#3b82c4]",
      messages: "bg-[#3faa5a]",
    },
  }}
`;

const AppsIcon = tiwi.view`
  flex
  items-center
  justify-center
  size-8
  text-primary
`;

//
// Component.
//

const MenuTitle: FC<MenuTitleProps> = props => {
  const { label, isBold } = props;
  const isBlack = useContext(OnBlack);
  // The press that opens its menu, its open state and its key come from the menu bar.
  return (
    <MenuTitleBox label={label} $look={isBlack ? "black" : "plain"}>
      <Text $weight={isBold ? "semibold" : "normal"} $tone={isBlack ? "inherit" : undefined}>{label}</Text>
    </MenuTitleBox>
  );
};

/** An app's menus as a row of titles, each opening its menu; while one is open, the pointer or
 *  Left and Right move to another (MenuBar). */
const MenuTitles: FC<MenuTitlesProps> = props => {
  const { app, menus, commands, room, testID, defaultOpen, onAction } = props;
  const titleOf = (label: string) => (room ? (
    <TitlePlace ref={room.titleRef(label)} measure role="none" style={{ ml: room.spaceBefore(label) }}><MenuTitle label={label} /></TitlePlace>
  ) : <MenuTitle label={label} />);
  if (commands) {
    return <CommandMenuBar registry={commands} testID={`${testID}-${app}`} defaultOpen={defaultOpen} title={(m) => titleOf(String(m.title))} />;
  }
  return <MenuBar menus={menus} onAction={onAction} testID={`${testID}-${app}`} defaultOpen={defaultOpen} title={(m) => titleOf(String(m.title))} />;
};

const Status: FC<StatusProps> = props => {
  const { clock, controlCenter, end, room, testID } = props;
  const isBlack = useContext(OnBlack);
  return (
    <StatusRow ref={room?.statusRef} measure={room !== undefined} role="group" aria-label={strings.status} $ink={isBlack ? "black" : "plain"}>
      {STATUS_ITEMS.slice(room ? STATUS_ITEMS.length - room.statusCount : 0).map(s => (
        <view key={s.name} role="image" aria-label={s.name}><Icon icon={s.icon} size={16} stroke={1.75} /></view>
      ))}
      {controlCenter ? (
        <MenuTitleBox ref={controlCenter.focusRef} label={strings.quick.controlCenter} isOpen={controlCenter.isOpen} popup="dialog" testID={`${testID}-control-center`} $look={isBlack ? "black" : "plain"} onPress={controlCenter.onPress}>
          <Icon icon={slidersHorizontal} size={16} stroke={1.75} />
        </MenuTitleBox>
      ) : null}
      {clock?.isDoNotDisturb ? <view role="image" aria-label={strings.notifications.doNotDisturbOn}><Icon icon={bellOff} size={16} stroke={1.75} /></view> : null}
      {clock ? (
        <MenuTitleBox ref={clock.focusRef} label={strings.notifications.center} isOpen={clock.isOpen} popup="dialog" testID={`${testID}-clock`} $look={isBlack ? "black" : "plain"} onPress={clock.onPress}>
          <Text $tone={isBlack ? "inherit" : undefined}>{strings.clockText}</Text>
        </MenuTitleBox>
      ) : (
        <Text aria-label={strings.clock} testID="desktop-clock" $tone={isBlack ? "inherit" : undefined}>{strings.clockText}</Text>
      )}
      {end}
    </StatusRow>
  );
};

/** The panel beside the cropped area: mounted while open and until the edge has covered it after
 *  closing; its content revealed `revealDelay` after the edge starts, on the edge's spring, and
 *  hidden at once when closing, on the same spring. Without motion, everything lands at once. */
const CropColumn: FC<CropColumnProps> = props => {
  const { crop, top, testID } = props;
  const { width, isOpen, screenWidth, screenHeight, motion, panel } = crop;
  const [isShown, setIsShown] = useState(isOpen);
  const [isRevealed, setIsRevealed] = useState(isOpen);
  useEffect(() => {
    if (isOpen) {
      setIsShown(true);
      const t = setTimeout(() => setIsRevealed(true), motion ? motion.revealDelay : 0);
      return () => clearTimeout(t);
    }
    setIsRevealed(false);
    // A critically damped spring is within half a point of 400 from rest after 1.5 times its
    // duration.
    const t = setTimeout(() => setIsShown(false), motion ? (motion.edgeOut ?? motion.edge)[0] * 1500 : 0);
    return () => clearTimeout(t);
  }, [isOpen]);
  if (!isOpen && !(motion && isShown)) {
    return null;
  }
  const isFull = motion ? isRevealed && isOpen : isOpen;
  const zoom = motion ? motion.zoomFrom : 1;
  // The fade starts from 1%, not from nothing: an element at no opacity cannot take the focus,
  // and the column takes it as it opens, before the fade has begun. 1% of the column's ink on
  // the black is under three levels of 255, not seen.

  return (
    <CropPanel role="none" style={{ abs: [screenWidth - width, top], w: width, h: screenHeight - top }}>
      <CropReveal
        role="none"
        spring={motion && (isFull ? motion.reveal ?? motion.edge : motion.revealOut ?? motion.edge)}
        style={{ opacity: isFull ? 1 : 0.01, scale: isFull ? 1 : zoom, transformOrigin: "top" }}
        testID={`${testID}-reveal`}
      >
        {panel}
      </CropReveal>
    </CropPanel>
  );
};

const AppButton: FC<AppButtonProps> = props => {
  const { app, kind, isFocused, onPress } = props;
  const name = MENUS[app].name;
  if (kind === "dock") {
    return (
      <DockItem role="none">
        <Tile label={name} testID={`desktop-${kind}-${app}`} $app={app} onPress={onPress}><Icon icon={ICON[app]} size={26} stroke={1.75} /></Tile>
        <Dot role="none" $on />
      </DockItem>
    );
  }
  return (
    <TaskButton label={name} isSelected={isFocused} testID={`desktop-${kind}-${app}`} $focused={isFocused} onPress={onPress}>
      <TaskIcon role="none" $app={app}><Icon icon={ICON[app]} size={14} stroke={2} /></TaskIcon>
      <Text>{name}</Text>
    </TaskButton>
  );
};

export const Desktop: FC<DesktopProps> = props => {
  const { layout = "bar-and-dock", initialFocus = "messages", openMenu, showsFocusedOnly, barFrame, barMiddle, barApp, dockStart, hasDock = true, hasWindows = true, statusEnd, clock, controlCenter, crop, wallpaper, isBarHidden, barMotion, windowsScale = 1, testID = "desktop" } = props;
  const isFrosted = useContext(Frost);
  const [focused, setFocused] = useState<AppId | null>(initialFocus);
  // Back to front.
  const [order, setOrder] = useState<AppId[]>(initialFocus === "files" ? ["messages", "files"] : ["files", "messages"]);
  // Files' commands: its window registers their handlers, and the menu bar is drawn from them.
  const filesCommands = useCommandRegistry(FILES_KEYMAP, FILES_MENUS);
  const commandsOf = (app: AppId) => (app === "files" ? filesCommands : undefined);
  const focus = (app: AppId | null) => {
    setFocused(app);
    if (app) setOrder((o) => [...o.filter((a) => a !== app), app]);
  };
  // Messages' items are all disabled: nothing to run until it moves onto commands.
  const act = (_app: AppId) => (_action: string) => {};
  const hasBar = layout === "bar-and-dock";

  const windowOf = (app: AppId): ReactNode => {
    const isActive = focused === app;
    const controls = hasBar ? "start" : "end";
    const menuBar = hasBar ? undefined : (
      <WindowMenus role="group" aria-label={strings.menuBar}>
        <MenuTitles app={app} menus={MENUS[app].menus} commands={commandsOf(app)} room={undefined} onAction={act(app)} testID={`${testID}-window`} />
      </WindowMenus>
    );
    const win = app === "files"
      ? <Files width={880} height={540} isActive={isActive} controls={controls} menuBar={menuBar} registry={filesCommands} testID={`${testID}-files`} />
      : <Messages start={4} width={780} height={520} isActive={isActive} controls={controls} menuBar={menuBar} replyAfterMs={1500} testID={`${testID}-messages`} />;
    return (
      <Place key={app} $at={showsFocusedOnly && layout === "bar-and-dock" ? `${app}-alone` : `${app}-${layout}`} role="none">
        {win}
        {isActive ? null : <Cover role="button" aria-label={strings.activate(MENUS[app].name)} focusable={false} onPress={() => focus(app)} testID={`${testID}-${app}-cover`} />}
      </Place>
    );
  };

  const f = hasBar ? barFrame : undefined;
  const isBlack = f?.look === "black";
  // The bar's padding is 8 pt short of where its first and last items' ink starts (the app's name
  // and the clock sit 8 pt into their own boxes).
  const frameStyle = f ? { h: f.h, pl: f.ps - 8, pr: f.pe - 8, ...(f.look === "strip" ? { mt: f.y, ml: f.x, mr: f.x, radius: f.radius } : {}) } : undefined;
  const barRoom = useBarRoom(barMiddle, f?.w ?? 0, f ? f.pe - 8 : 0, STATUS_ITEMS.length);
  const room = barMiddle ? barRoom : undefined;
  const c = isBlack ? crop : undefined;
  // Cropped (T225): the area's end edge moves in by the crop, its two corners at the edge's
  // radius; its contents keep the screen's width and place.
  // The area's top edge over the bar (T310), the wallpaper and the windows held in place against it.
  const barHidden = isBlack && isBarHidden ? -(f?.h ?? 0) : 0;
  const moveStyle = barMotion ? { motion: { d: barMotion.d, e: [...barMotion.e] } } : {};
  const areaStyle = c
    ? { corners: [f!.area, c.edgeRadius, c.edgeRadius, f!.area], mr: c.isOpen ? c.width : 0 }
    : { radius: f?.area };
  const below = (node: ReactNode) => (isBlack ? (
    <RoundedArea role="none" testID={`${testID}-area`} spring={c?.motion && (c.isOpen ? c.motion.edge : c.motion.edgeOut ?? c.motion.edge)} style={{ ...areaStyle, mt: barHidden, ...moveStyle }}>
      {wallpaper ? <WallpaperLayer role="none" style={{ top: -(f?.h ?? 0) - barHidden, ...moveStyle }}>{wallpaper}</WallpaperLayer> : null}
      {c ? <AreaContent role="none" style={{ w: c.screenWidth }}>{node}</AreaContent> : node}
      {c?.isOpen ? (
        <CropShield role="button" aria-label={strings.notifications.closeColumn} focusable={false} testID={`${testID}-shield`} onPress={c.onDesktopPress} />
      ) : null}
    </RoundedArea>
  ) : node);
  const pressBackground = () => focus(null);

  return (
    <Screen role="none" testID={testID} $black={isBlack ? "yes" : "no"}>
      {c ? <CropColumn crop={c} top={f!.h} testID={testID} /> : null}
      {hasBar ? (
        <OnBlack.Provider value={isBlack}>
        <TopBar ref={room?.barRef} measure={room !== undefined} role="group" aria-label={strings.menuBar} testID={`${testID}-menubar`} $look={f?.look ?? "plain"} style={frameStyle}>
          {barApp ? (
            <>
              <AppName role="none"><Text $weight="semibold" $tone={isBlack ? "inherit" : undefined} testID={`${testID}-app-name`}>{barApp.name}</Text></AppName>
              <MenuTitles app="messages" menus={barApp.menus} commands={undefined} room={room} onAction={act("messages")} testID={`${testID}-bar`} defaultOpen={openMenu} />
            </>
          ) : focused ? (
            <>
              <AppName role="none"><Text $weight="semibold" $tone={isBlack ? "inherit" : undefined} testID={`${testID}-app-name`}>{MENUS[focused].name}</Text></AppName>
              <MenuTitles app={focused} menus={MENUS[focused].menus} commands={commandsOf(focused)} room={room} onAction={act(focused)} testID={`${testID}-bar`} defaultOpen={openMenu} />
            </>
          ) : null}
          <Spacer role="none" />
          <Status clock={clock} controlCenter={controlCenter} end={statusEnd} room={room} testID={testID} />
        </TopBar>
        </OnBlack.Provider>
      ) : null}
      {below(<>
      <Area role="none" style={{ mt: -barHidden, scale: windowsScale, ...moveStyle }}>
        <Background role="none" onPress={pressBackground} testID={`${testID}-background`} />
        {hasWindows ? (showsFocusedOnly ? order.filter((app) => app === focused) : order).map(windowOf) : null}
      </Area>
      {hasBar && hasDock ? (
        <DockRow role="none" style={c?.isDockRecentered ? { pr: c.isOpen ? c.width : 0 } : undefined}>
          <DockBox $frosted={isFrosted} role="toolbar" aria-label={strings.dock} testID={`${testID}-dock`}>
            {dockStart}
            {APPS.map((a) => <AppButton key={a} app={a} kind="dock" isFocused={focused === a} onPress={() => focus(a)} />)}
          </DockBox>
        </DockRow>
      ) : null}
      </>)}
      {hasBar ? null : (
        <TaskBar role="toolbar" aria-label={strings.taskbar} testID={`${testID}-taskbar`}>
          <AppsIcon role="image" aria-label={strings.apps}><Icon icon={layoutGrid} size={16} stroke={1.75} /></AppsIcon>
          {APPS.map((a) => <AppButton key={a} app={a} kind="taskbar" isFocused={focused === a} onPress={() => focus(a)} />)}
          <Spacer role="none" />
          <Status clock={clock} controlCenter={controlCenter} room={undefined} testID={testID} />
        </TaskBar>
      )}
    </Screen>
  );
};
