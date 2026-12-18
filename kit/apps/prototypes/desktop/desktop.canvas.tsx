// The desktop shell prototype on the canvas: the two layouts put to the owner (Q149 (b) and
// (c)), each a whole screen with Files and Messages as windows. Neither is the shell yet. Each
// entry gets a fresh database from both apps' fixtures when it is opened.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Preview } from "@rouge-kit/components";
import { Desktop } from "./Desktop.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

const Note = tiwi.text`text-xs text-tertiary whitespace-normal w-[1440px]`;
const ScreenBox = tiwi.view`w-[1440px] h-[900px] overflow-hidden`;
const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;
const OPTIONS = { group: GROUP, size: [1488, 984] as [number, number], padding: 24, background: "sunken" as const, db: FIXTURE, now: NOW };

export const BarAndDock = entry("Desktop: global menu bar and dock (compare)", () => (
  <view className="flex flex-col gap-3">
    <ScreenBox><Desktop layout="bar-and-dock" testID="bar" /></ScreenBox>
    <Note>The focused app's menus in a bar at the top of the screen, the running apps in a dock at the bottom, the window controls at the top start, as on a Mac. Press a window to focus it, the background to focus none; Files' File and Go menus work.</Note>
  </view>
), OPTIONS);

export const Taskbar = entry("Desktop: menus in the window and a taskbar (compare)", () => (
  <view className="flex flex-col gap-3">
    <ScreenBox><Desktop layout="taskbar" testID="task" /></ScreenBox>
    <Note>Each app's menus in a row under its title bar, the apps, status and clock in a taskbar at the bottom, the window controls at the top end, as on Windows and many Linux desktops. The same menus as the other layout, from one definition.</Note>
  </view>
), OPTIONS);

export const BarMenuOpen = entry("Desktop: a menu bar menu open", () => (
  <view className="flex flex-col gap-3">
    <ScreenBox><Preview><Desktop layout="bar-and-dock" initialFocus="files" openMenu="File" focusedOnly testID="barmenu" /></Preview></ScreenBox>
    <Note>Files' File menu open from the global menu bar (the Files window alone): rows of 24 pt, a regular control's height, as in every menu; shortcuts in the tertiary text tone. While a menu is open, the pointer on another title opens that menu in its place with no press, and Left and Right move to the menu before or after, as on a Mac; with none open, the pointer over the titles opens nothing. A press on the open menu's title closes it.</Note>
  </view>
), OPTIONS);
