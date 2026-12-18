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
// Values that are ours, to judge in the canvas: the menu bar 28 pt on the popup material
// (frosted-2 over the popup blur) with a hairline under it; menu titles 24 pt tall, 8 pt sides,
// radius 6, the open one on fill-2; the dock's tiles 48 pt, radius 12, 6 pt apart in a 6 pt inset
// on the same material, radius 18, 8 pt above the screen's edge, a 4 pt dot under a running app;
// the taskbar 44 pt with a hairline over it, its buttons 32 pt, radius 8, the focused one on
// fill-2; the in-window menu row 28 pt. The menus' rows are the library's one menu size (24 pt).
import { createContext, useContext, useRef, useState, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { batteryFull, folder, layoutGrid, messageCircle, volume2, wifi } from "@rouge-kit/icons";
import { Icon, MenuBar, Text, pressable, useForced, type IconProps } from "@rouge-kit/components";
import { Files } from "../files/Files.tsx";
import { Messages } from "../messages/Messages.tsx";
import { MENUS, type AppId, type AppMenu } from "./menus.ts";
import { strings } from "./strings.ts";
import type { BarFrame } from "./screen-corners.tsx";

export type DesktopLayout = "bar-and-dock" | "taskbar";

const APPS: AppId[] = ["files", "messages"];
const ICON: Record<AppId, IconProps["icon"]> = { files: folder, messages: messageCircle };

// ------------------------------------------------------------------ the screen

const Screen = tiwi.view`w-full h-full flex flex-col ${{ black: { no: "bg-linear-to-br from-[#3d4a5c] via-[#5b4a6b] to-[#8a6a52]", yes: "bg-black" } }}`;
// With the black bar (T133, screen-corners.tsx), the wallpaper, the windows and the dock in an
// area of their own under it, its corners rounded (the radius in style).
const RoundedArea = tiwi.view`flex flex-col grow min-h-0 overflow-hidden corner-continuous bg-linear-to-br from-[#3d4a5c] via-[#5b4a6b] to-[#8a6a52]`;
// On the black bar, the menu titles and the status take the dark appearance's inks: primary
// (white at 90%), the open title on fill-2 (white at 12%).
const OnBlack = createContext(false);
const Background = tiwi.view`absolute inset-0`;
const Area = tiwi.view`relative grow min-h-0`;

// Where each window sits, per layout (fixed: nothing moves).
const Place = tiwi.view`absolute ${{
  at: {
    "files-bar-and-dock": "left-[48px] top-[56px]",
    "messages-bar-and-dock": "left-[600px] top-[212px]",
    "files-taskbar": "left-[48px] top-[32px]",
    "messages-taskbar": "left-[600px] top-[184px]",
    // A window shown alone under an open menu-bar menu (a preview): clear of the menu, which
    // would otherwise lie over the window's controls and be measured in their place by the
    // picture checks (a snapshot's tree does not say what an overlay covers).
    "files-alone": "left-[264px] top-[56px]",
    "messages-alone": "left-[600px] top-[212px]",
  },
}}`;
// An unfocused window's cover: it takes the first press, which focuses the window.
const Cover = tiwi.view`absolute inset-0`;

// ------------------------------------------------------------------ menus

const MenuTitleBox = tiwi.view`flex flex-row items-center h-6 px-2 rounded-md corner-continuous ${{ look: { plain: "active:bg-fill-2", "plain-open": "active:bg-fill-2 bg-fill-2", black: "active:bg-white/12", "black-open": "active:bg-white/12 bg-white/12" } }}`;

function MenuTitle({ label, bold, t }: { label: string; bold?: boolean; t: { onPress: () => void; open: boolean; popup: "menu"; testID: string } }) {
  const forced = useForced(undefined);
  const black = useContext(OnBlack);
  return (
    <MenuTitleBox {...pressable({ ...t, label }, forced)} $look={`${black ? "black" : "plain"}${t.open ? "-open" : ""}`}>
      <Text $weight={bold ? "semibold" : "normal"} $tone={black ? "inherit" : undefined}>{label}</Text>
    </MenuTitleBox>
  );
}

/** An app's menus as a row of titles, each opening its menu; while one is open, the pointer or
 *  Left and Right move to another (MenuBar). */
function MenuTitles({ app, menus, onAction, testID, defaultOpen }: { app: AppId; menus: AppMenu[]; onAction: (action: string) => void; testID: string; defaultOpen?: string }) {
  return <MenuBar menus={menus} onAction={onAction} testID={`${testID}-${app}`} defaultOpen={defaultOpen} title={(m, t) => <MenuTitle label={m.title} t={t} />} />;
}

// The global menu bar: the focused app's name and menus at the start, the status at the end.
// With a frame (T133, screen-corners.tsx): its height, padding and look from the frame; floating, a
// hairline all round (line-2, as a window's edge); black, a band in the dark appearance's ink.
const TopBar = tiwi.view`flex flex-row items-center shrink-0 h-7 px-2 gap-0.5 ${{ look: {
  plain: "bg-frosted-2 backdrop-blur-popup border-b-hairline border-line-1",
  strip: "bg-frosted-2 backdrop-blur-popup border-hairline border-line-2 corner-continuous",
  black: "bg-black text-white/90",
} }}`;
const AppName = tiwi.view`flex flex-row items-center h-6 px-2`;
const Spacer = tiwi.view`grow`;
const StatusRow = tiwi.view`flex flex-row items-center gap-3 px-2 ${{ ink: { plain: "text-primary", black: "text-white/90" } }}`;

// The menu row in a window, under its title bar.
const WindowMenus = tiwi.view`flex flex-row items-center shrink-0 h-7 px-2 gap-0.5`;

function Status() {
  const black = useContext(OnBlack);
  return (
    <StatusRow role="group" aria-label={strings.status} $ink={black ? "black" : "plain"}>
      <view role="image" aria-label={strings.wifi}><Icon icon={wifi} size={16} stroke={1.75} /></view>
      <view role="image" aria-label={strings.volume}><Icon icon={volume2} size={16} stroke={1.75} /></view>
      <view role="image" aria-label={strings.battery}><Icon icon={batteryFull} size={16} stroke={1.75} /></view>
      <Text aria-label={strings.clock} testID="desktop-clock" $tone={black ? "inherit" : undefined}>{strings.clockText}</Text>
    </StatusRow>
  );
}

// ------------------------------------------------------------------ the dock and the taskbar

const DockRow = tiwi.view`flex flex-row justify-center shrink-0 pb-2`;
const DockBox = tiwi.view`flex flex-row items-end gap-1.5 p-1.5 rounded-[18px] corner-continuous bg-frosted-2 backdrop-blur-popup border-hairline border-line-1`;
const DockItem = tiwi.view`flex flex-col items-center gap-1`;
const Tile = tiwi.view`flex items-center justify-center size-12 rounded-xl corner-continuous text-white ${{ app: { files: "bg-[#3b82c4] active:bg-[#2f6a9f]", messages: "bg-[#3faa5a] active:bg-[#338a49]" } }}`;
const Dot = tiwi.view`size-1 rounded-full ${{ on: "bg-inverse" }}`;

const TaskBar = tiwi.view`flex flex-row items-center shrink-0 h-11 px-2 gap-1 bg-frosted-2 backdrop-blur-popup border-t-hairline border-line-1`;
const TaskButton = tiwi.view`flex flex-row items-center h-8 px-3 gap-2 rounded-lg corner-continuous text-primary active:bg-fill-3 ${{ focused: "bg-fill-2" }}`;
const TaskIcon = tiwi.view`flex items-center justify-center size-5 rounded-md corner-continuous text-white ${{ app: { files: "bg-[#3b82c4]", messages: "bg-[#3faa5a]" } }}`;

function AppButton({ app, focused, onPress, kind }: { app: AppId; focused: boolean; onPress: () => void; kind: "dock" | "taskbar" }) {
  const forced = useForced(undefined);
  const name = MENUS[app].name;
  const host = pressable({ onPress, label: name, testID: `desktop-${kind}-${app}` }, forced);
  if (kind === "dock") {
    return (
      <DockItem role="none">
        <Tile {...host} $app={app}><Icon icon={ICON[app]} size={26} stroke={1.75} /></Tile>
        <Dot role="none" $on />
      </DockItem>
    );
  }
  return (
    <TaskButton {...host} $focused={focused} aria-selected={focused}>
      <TaskIcon role="none" $app={app}><Icon icon={ICON[app]} size={14} stroke={2} /></TaskIcon>
      <Text>{name}</Text>
    </TaskButton>
  );
}

// ------------------------------------------------------------------ the desktop

export interface DesktopProps {
  layout?: DesktopLayout;
  /** The app focused when the desktop opens (null: none). Default: Messages, in front. */
  initialFocus?: AppId | null;
  /** Previews only: this menu of the focused app (by title) open in the global menu bar. */
  openMenu?: string;
  /** Previews only: the focused app's window alone. */
  focusedOnly?: boolean;
  /** The menu bar's frame on a screen with rounded corners (T133, screen-corners.tsx); without
   *  it, the bar as today. */
  barFrame?: BarFrame;
  testID?: string;
}

export function Desktop({ layout = "bar-and-dock", initialFocus = "messages", openMenu, focusedOnly, barFrame, testID = "desktop" }: DesktopProps) {
  const [focused, setFocused] = useState<AppId | null>(initialFocus);
  // Back to front.
  const [order, setOrder] = useState<AppId[]>(initialFocus === "files" ? ["messages", "files"] : ["files", "messages"]);
  const handlers = useRef<Record<AppId, { current: ((action: string) => void) | null }>>({ files: { current: null }, messages: { current: null } });
  const focus = (app: AppId | null) => {
    setFocused(app);
    if (app) setOrder((o) => [...o.filter((a) => a !== app), app]);
  };
  const act = (app: AppId) => (action: string) => handlers.current[app].current?.(action);
  const bar = layout === "bar-and-dock";

  const windowOf = (app: AppId): ReactNode => {
    const active = focused === app;
    const controls = bar ? "start" : "end";
    const menuBar = bar ? undefined : (
      <WindowMenus role="group" aria-label={strings.menuBar}>
        <MenuTitles app={app} menus={MENUS[app].menus} onAction={act(app)} testID={`${testID}-window`} />
      </WindowMenus>
    );
    const win = app === "files"
      ? <Files width={880} height={540} active={active} controls={controls} menuBar={menuBar} menuRef={handlers.current.files} testID={`${testID}-files`} />
      : <Messages start={4} width={780} height={520} active={active} controls={controls} menuBar={menuBar} replyAfterMs={1500} testID={`${testID}-messages`} />;
    return (
      <Place key={app} $at={focusedOnly && layout === "bar-and-dock" ? `${app}-alone` : `${app}-${layout}`} role="none">
        {win}
        {active ? null : <Cover role="button" aria-label={strings.activate(MENUS[app].name)} focusable={false} onPress={() => focus(app)} testID={`${testID}-${app}-cover`} />}
      </Place>
    );
  };

  const f = bar ? barFrame : undefined;
  const black = f?.look === "black";
  // The bar's padding is 8 pt short of where its first and last items' ink starts (the app's name
  // and the clock sit 8 pt into their own boxes).
  const frameStyle = f ? { h: f.h, pl: f.ps - 8, pr: f.pe - 8, ...(f.look === "strip" ? { mt: f.y, ml: f.x, mr: f.x, radius: f.radius } : {}) } : undefined;
  const below = (node: ReactNode) => (black ? <RoundedArea role="none" testID={`${testID}-area`} style={{ radius: f!.area }}>{node}</RoundedArea> : node);

  return (
    <Screen role="none" testID={testID} $black={black ? "yes" : "no"}>
      {bar ? (
        <OnBlack.Provider value={black}>
        <TopBar role="group" aria-label={strings.menuBar} testID={`${testID}-menubar`} $look={f?.look ?? "plain"} style={frameStyle}>
          {focused ? (
            <>
              <AppName role="none"><Text $weight="semibold" $tone={black ? "inherit" : undefined} testID={`${testID}-app-name`}>{MENUS[focused].name}</Text></AppName>
              <MenuTitles app={focused} menus={MENUS[focused].menus} onAction={act(focused)} testID={`${testID}-bar`} defaultOpen={openMenu} />
            </>
          ) : null}
          <Spacer role="none" />
          <Status />
        </TopBar>
        </OnBlack.Provider>
      ) : null}
      {below(<>
      <Area role="none">
        <Background role="none" onPress={() => focus(null)} testID={`${testID}-background`} />
        {(focusedOnly ? order.filter((app) => app === focused) : order).map(windowOf)}
      </Area>
      {bar ? (
        <DockRow role="none">
          <DockBox role="toolbar" aria-label={strings.dock} testID={`${testID}-dock`}>
            {APPS.map((a) => <AppButton key={a} app={a} kind="dock" focused={focused === a} onPress={() => focus(a)} />)}
          </DockBox>
        </DockRow>
      ) : null}
      </>)}
      {bar ? null : (
        <TaskBar role="toolbar" aria-label={strings.taskbar} testID={`${testID}-taskbar`}>
          <view role="image" aria-label={strings.apps} className="flex items-center justify-center size-8 text-primary"><Icon icon={layoutGrid} size={16} stroke={1.75} /></view>
          {APPS.map((a) => <AppButton key={a} app={a} kind="taskbar" focused={focused === a} onPress={() => focus(a)} />)}
          <Spacer role="none" />
          <Status />
        </TaskBar>
      )}
    </Screen>
  );
}
