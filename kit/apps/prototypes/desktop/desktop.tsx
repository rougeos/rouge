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
import { asterisk, batteryFull, batteryLevel, bellOff, chevronsRight, folder, layoutGrid, messageCircle, volume2, wifi } from "@rouge-kit/icons";
import { CommandMenuBar, Icon, MenuBar, Pressable, Text, type IconProps, type MenuBarMenu } from "@rouge-kit/components";
import { useCommandRegistry, type CommandRegistry } from "@rouge-kit/commands";
import { FILES_KEYMAP, FILES_MENUS } from "../files/commands.ts";
import { Files } from "../files/files.tsx";
import { MESSAGES_KEYMAP, MESSAGES_MENUS } from "../messages/commands.ts";
import { Messages } from "../messages/messages.tsx";
import { strings as files } from "../files/strings.ts";
import { strings as messages } from "../messages/strings.ts";
import { strings } from "./strings.ts";
import type { BarFrame } from "./screen-corners.ts";
import { MORE, useBarRoom, type BarRoom, type BarRoomAsked } from "./useBarRoom.ts";
import { useCameLater } from "./useCameLater.ts";
import { Frost } from "@rouge-kit/lock-look";

//
// Types.
//

export type DesktopLayout = "bar-and-dock" | "taskbar";

type AppId = "files" | "messages";

//
// Constants.
//

const APPS: AppId[] = ["files", "messages"];
const NAME: Record<AppId, string> = { files: files.appName, messages: messages.appName };
const ICON: Record<AppId, IconProps["icon"]> = { files: folder, messages: messageCircle };

// On the black bar, the menu titles and the status take the dark appearance's inks: primary
// (white at 90%), the open title on fill-2 (white at 12%).
const OnBlack = createContext(false);

const NO_TITLES: readonly string[] = [];
const NO_SIZE = [0, 0] as const;

/** How many status items there are before the clock. */
const STATUS_ITEMS = 3;

//
// Props.
//

interface MenuTitleProps {
  readonly label: string;
  readonly isBold?: boolean;
}

interface MenuTitlesProps {
  readonly app: AppId;
  /** The app's commands: its menu bar is drawn from them, as the shell will draw an app's
   *  published menus (D80). */
  readonly commands: CommandRegistry;
  readonly testID: string;
  readonly defaultOpen?: string;
}

interface RoomMenusProps {
  readonly menus: readonly MenuBarMenu[];
  readonly room: BarRoom;
  readonly testID: string;
  readonly defaultOpen: string | undefined;
}

interface StatusProps {
  readonly clock: DesktopClock | undefined;
  readonly end?: ReactNode;
  /** The bar's room, when its items give way (T606); undefined for all of them. */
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
  /** What it opens holds the Control Center too, and its name says so (the owner, 2026-12-21:
   *  "Let's have a combined center + clock button"; 2026-12-23: "Let's try with just the time at
   *  the top, without the control center icon."). Without it, the notifications alone. */
  readonly hasControls?: boolean;
  /** The clock's control, for the focus to go back to when its panel closes (T225). */
  readonly focusRef?: RefObject<HostNode | null>;
  readonly onPress: () => void;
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
  /** Drawn on the black beside the area, under the bar, while open. */
  readonly panel: ReactNode;
  /** The panel is there: the focus may move into it. */
  readonly onReveal?: () => void;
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
  /** Previews only, with a frame: an app's name and menus in the bar in place of the focused
   *  window's, laid out by the room there is (T606, useBarRoom). */
  readonly barApp?: { readonly name: string; readonly menus: readonly MenuBarMenu[]; readonly room: BarRoomAsked };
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
  /** Files' commands, when the caller runs them too (the launcher and the list of shortcuts, T741). */
  readonly filesCommands?: CommandRegistry;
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

  ${{
    moves: {
      in: `
        motion-move
      `,
      out: `
        motion-move-out
      `,
    },
  }}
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
// It moves on the system's standard (D229, kit/docs/motion.md; the owner, 2026-12-23: "Yes, let's use
// the standard motion."), as the edge beside it does: the edge on Move, the panel on Appear, fading
// and growing from 96% from its top, under the bar. It starts 40 ms after the edge (the owner,
// 2026-12-23: "Let's move the delay to 40ms."). It names no motion of its own: Appear, 0.25 s in and
// 0.2 s out, is what an entrance and an exit play by default. It blurs as it fades (the owner,
// 2026-12-21, T193: "let's try using a blur-fade on the content instead of just fade", and
// 2026-12-26: "In terms of standard animation I was talking about the motion. I do want the blur.").
const CropPanel = tiwi.view`
  absolute
  exit-standard-blur

  ${{
    comes: `
      enter-standard-blur
      enter-delay-40
    `,
  }}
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
    // The clock on the black bar: its box reaches 8 pt before the time, into the gap after the
    // battery, and to the status row's end, so that the time sits where the menu bar's does (T430:
    // 12 pt after the battery, 16 pt from the screen's end, on the column's content edge), with
    // the open highlight 8 pt around it as every menu title's.
    flush: `
      -ms-2
    `,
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

// A title's place in a bar that lays out its menus by the room there is: the space before it is in
// style.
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

// The system menu's place at the black bar's very start, as the menu bar has it (T430): the icon
// set's asterisk, a placeholder, in a 24 pt box with 8 pt sides.
const SystemMark = tiwi.view`
  flex
  flex-row
  items-center
  h-6
  px-2
`;

const ClockPlace = tiwi.view`
  flex
  shrink-0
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
    // Ends in the clock's box, which brings its own 8 pt.
    endsInClock: `
      pe-0
    `,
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
  const { app, commands, testID, defaultOpen } = props;
  // A bar of the app's own: an open menu does not stay open under another app's titles.
  return <CommandMenuBar key={app} registry={commands} testID={`${testID}-${app}`} defaultOpen={defaultOpen} title={(m) => <MenuTitle label={String(m.title)} />} />;
};

/** The menus of a bar with little room: those with a title, and one more for the others, each as a
 *  menu in it (T606). */
const RoomMenus: FC<RoomMenusProps> = props => {
  const { menus, room, testID, defaultOpen } = props;
  const rest = menus.slice(room.titleCount);
  const more: MenuBarMenu = {
    title: strings.moreMenus,
    entries: rest.map(m => ({ value: `more-${String(m.title)}`, label: m.title, submenu: m.entries })),
  };
  return (
    <MenuBar
      // For a picture: the last menu can only be open from the start once it is there.
      key={defaultOpen && rest.length > 0 ? "more" : "all"}
      menus={[...menus.slice(0, room.titleCount), ...(rest.length > 0 ? [more] : [])]}
      testID={testID}
      defaultOpen={defaultOpen}
      title={m => (m.title === strings.moreMenus ? (
        <TitlePlace role="none" style={{ ml: room.spaceBefore(MORE) }}>
          <MenuTitleBox label={strings.moreMenus} $look="black"><Icon icon={chevronsRight} size={16} stroke={1.75} /></MenuTitleBox>
        </TitlePlace>
      ) : (
        <TitlePlace ref={room.titleRef(String(m.title))} measure role="none" style={{ ml: room.spaceBefore(String(m.title)) }}>
          <MenuTitle label={String(m.title)} />
        </TitlePlace>
      ))}
      onAction={() => undefined}
    />
  );
};

const Status: FC<StatusProps> = props => {
  const { clock, end, room, testID } = props;
  const isBlack = useContext(OnBlack);
  const count = room ? room.statusCount : STATUS_ITEMS;
  return (
    <StatusRow role="group" aria-label={strings.status} $ink={isBlack ? "black" : "plain"} $endsInClock={isBlack && !!clock && !end}>
      {isBlack ? (
        // The black bar's icons are the menu bar's (T430): Wi-Fi as its fan, sound filled, the
        // battery drawn to its level (82%, the bar's own canvas's).
        <>
          {count > 2 ? <view role="image" aria-label={strings.wifi} testID={`${testID}-wifi`}><Icon icon={wifi} size={16} /></view> : null}
          {count > 1 ? <view role="image" aria-label={strings.volume} testID={`${testID}-volume`}><Icon icon={volume2} isFilled size={16} /></view> : null}
          {count > 0 ? <view role="image" aria-label={strings.battery} testID={`${testID}-battery`}><Icon icon={batteryLevel(82, false)} size={16} /></view> : null}
        </>
      ) : (
        <>
          <view role="image" aria-label={strings.wifi}><Icon icon={wifi} size={16} /></view>
          <view role="image" aria-label={strings.volume}><Icon icon={volume2} size={16} stroke={1.75} /></view>
          <view role="image" aria-label={strings.battery}><Icon icon={batteryFull} size={16} stroke={1.75} /></view>
        </>
      )}
      {clock?.isDoNotDisturb ? <view role="image" aria-label={strings.notifications.doNotDisturbOn}><Icon icon={bellOff} size={16} stroke={1.75} /></view> : null}
      {clock ? (
        <MenuTitleBox ref={clock.focusRef} label={clock.hasControls ? strings.notifications.centerAndControls : strings.notifications.center} isOpen={clock.isOpen} popup="dialog" testID={`${testID}-clock`} $look={isBlack ? "black" : "plain"} $flush={isBlack} onPress={clock.onPress}>
          <Text $tone={isBlack ? "inherit" : undefined}>{strings.clockText}</Text>
        </MenuTitleBox>
      ) : (
        <ClockPlace ref={room?.clockRef} measure={room !== undefined} role="none">
          <Text aria-label={strings.clock} testID="desktop-clock" $tone={isBlack ? "inherit" : undefined}>{strings.clockText}</Text>
        </ClockPlace>
      )}
      {end}
    </StatusRow>
  );
};

/** The panel beside the cropped area, on the black under the bar. Open as the desktop appears, it is
 *  there at once, as everything else is; opened later, it comes in. */
const CropColumn: FC<CropColumnProps> = props => {
  const { crop, top, testID } = props;
  const { width, isOpen, screenWidth, screenHeight, panel, onReveal } = crop;
  const cameLater = useCameLater(isOpen ? ["panel"] : []);
  useEffect(() => {
    if (isOpen) {
      onReveal?.();
    }
  }, [isOpen]);
  if (!isOpen) {
    return null;
  }

  return (
    <CropPanel role="none" testID={`${testID}-reveal`} $comes={cameLater("panel")} style={{ abs: [screenWidth - width, top], w: width, h: screenHeight - top, transformOrigin: "top" }}>{panel}</CropPanel>
  );
};

const AppButton: FC<AppButtonProps> = props => {
  const { app, kind, isFocused, onPress } = props;
  const name = NAME[app];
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
  const { layout = "bar-and-dock", initialFocus = "messages", openMenu, showsFocusedOnly, barFrame, barApp, dockStart, hasDock = true, hasWindows = true, statusEnd, clock, crop, wallpaper, isBarHidden, barMotion, windowsScale = 1, filesCommands: givenCommands, testID = "desktop" } = props;
  const isFrosted = useContext(Frost);
  const [focused, setFocused] = useState<AppId | null>(initialFocus);
  // Back to front.
  const [order, setOrder] = useState<AppId[]>(initialFocus === "files" ? ["messages", "files"] : ["files", "messages"]);
  // Each app's commands: its window registers their handlers, and the menu bar is drawn from them.
  const ownCommands = useCommandRegistry(FILES_KEYMAP, FILES_MENUS);
  const filesCommands = givenCommands ?? ownCommands;
  const messagesCommands = useCommandRegistry(MESSAGES_KEYMAP, MESSAGES_MENUS);
  const commandsOf: Record<AppId, CommandRegistry> = { files: filesCommands, messages: messagesCommands };
  const focus = (app: AppId | null) => {
    setFocused(app);
    if (app) setOrder((o) => [...o.filter((a) => a !== app), app]);
  };
  const hasBar = layout === "bar-and-dock";

  const windowOf = (app: AppId): ReactNode => {
    const isActive = focused === app;
    const controls = hasBar ? "start" : "end";
    const menuBar = hasBar ? undefined : (
      <WindowMenus role="group" aria-label={strings.menuBar}>
        <MenuTitles app={app} commands={commandsOf[app]} testID={`${testID}-window`} />
      </WindowMenus>
    );
    const win = app === "files"
      ? <Files width={880} height={540} isActive={isActive} controls={controls} menuBar={menuBar} registry={filesCommands} testID={`${testID}-files`} />
      : <Messages start={4} width={780} height={520} isActive={isActive} controls={controls} menuBar={menuBar} registry={messagesCommands} replyAfterMs={1500} testID={`${testID}-messages`} />;
    return (
      <Place key={app} $at={showsFocusedOnly && layout === "bar-and-dock" ? `${app}-alone` : `${app}-${layout}`} role="none">
        {win}
        {isActive ? null : <Cover role="button" aria-label={strings.activate(NAME[app])} focusable={false} onPress={() => focus(app)} testID={`${testID}-${app}-cover`} />}
      </Place>
    );
  };

  const f = hasBar ? barFrame : undefined;
  const isBlack = f?.look === "black";
  // The bar's padding is 8 pt short of where its first and last items' ink starts (the app's name
  // and the clock sit 8 pt into their own boxes).
  const frameStyle = f ? { h: f.h, pl: f.ps - 8, pr: f.pe - 8, ...(f.look === "strip" ? { mt: f.y, ml: f.x, mr: f.x, radius: f.radius } : {}) } : undefined;
  const barRoom = useBarRoom(f ? barApp?.room : undefined, barApp ? barApp.menus.map(m => String(m.title)) : NO_TITLES, f ? [f.w, f.h] : NO_SIZE, f ? f.pe - 8 : 0, STATUS_ITEMS);
  const room = f && barApp ? barRoom : undefined;
  const c = isBlack ? crop : undefined;
  // The area's top edge over the bar (T310), the wallpaper and the windows held in place against it.
  const barHidden = isBlack && isBarHidden ? -(f?.h ?? 0) : 0;
  const moveStyle = barMotion ? { motion: { d: barMotion.d, e: [...barMotion.e] } } : {};
  // Cropped (T225): the area's end edge moves in by the crop, its two corners as the others; its
  // contents, the dock included, keep the screen's width and place.
  const areaStyle = { radius: f?.area, mr: c ? (c.isOpen ? c.width : 0) : undefined, mt: barHidden, ...moveStyle };
  const below = (node: ReactNode) => (isBlack ? (
    <RoundedArea role="none" testID={`${testID}-area`} style={areaStyle} $moves={c ? (c.isOpen ? "in" : "out") : undefined}>
      {wallpaper ? <WallpaperLayer role="none" style={moveStyle}>{wallpaper}</WallpaperLayer> : null}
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
          {isBlack ? <SystemMark role="image" aria-label={strings.systemMenu}><Icon icon={asterisk} size={16} stroke={1.75} /></SystemMark> : null}
          {barApp && room ? (
            <>
              <AppName role="none"><Text $weight="semibold" $tone="inherit" testID={`${testID}-app-name`}>{barApp.name}</Text></AppName>
              <RoomMenus menus={barApp.menus} room={room} testID={`${testID}-bar`} defaultOpen={openMenu} />
            </>
          ) : focused ? (
            <>
              <AppName role="none"><Text $weight="semibold" $tone={isBlack ? "inherit" : undefined} testID={`${testID}-app-name`}>{NAME[focused]}</Text></AppName>
              <MenuTitles app={focused} commands={commandsOf[focused]} testID={`${testID}-bar`} defaultOpen={openMenu} />
            </>
          ) : null}
          <Spacer role="none" />
          <Status clock={clock} end={statusEnd} room={room} testID={testID} />
        </TopBar>
        </OnBlack.Provider>
      ) : null}
      {below(<>
      <Area role="none" style={{ mt: -barHidden, scale: windowsScale, ...moveStyle }}>
        <Background role="none" onPress={pressBackground} testID={`${testID}-background`} />
        {hasWindows ? (showsFocusedOnly ? order.filter((app) => app === focused) : order).map(windowOf) : null}
      </Area>
      {hasBar && hasDock ? (
        <DockRow role="none">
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
          <Status clock={clock} room={undefined} testID={testID} />
        </TaskBar>
      )}
    </Screen>
  );
};
