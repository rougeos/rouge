// The dock's design round (T780), in the canvas only: made-up apps, windows, files and downloads,
// on a whole screen. "Choose" is live, with a switch for each question of the round; "what an icon
// can say" shows every state at once. The other entries are the same screen held in one state, for
// pictures. The app icons are the drawn set of T224, which is not what this round is about, and the
// two folders are stand-ins.
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { SCREEN_H, SCREEN_W } from "./dock-geometry.ts";
import { DockChoose } from "./dockChoose.tsx";
import { DockStates } from "./dockStates.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Dock";
const SCREEN = { group: GROUP, size: [SCREEN_W + 48, SCREEN_H + 112] as [number, number], padding: 24, db: `${FILES}\n${MESSAGES}`, now: NOW };

//
// Entries.
//

export const DockChooseEntry = entry("Dock: choose", () => <DockChoose />, SCREEN);

export const DockStatesEntry = entry("Dock: what an icon can say", () => <DockStates />, { group: GROUP, size: [1168, 500], padding: 24 });

export const DockFolderGrid = entry("Dock, held: a folder as a grid", () => <Preview><DockChoose initialFolder="downloads" /></Preview>, SCREEN);

export const DockFolderList = entry("Dock, held: a folder as a list", () => <Preview><DockChoose initial={{ folder: "list" }} initialFolder="downloads" /></Preview>, SCREEN);

export const DockMinimizedBeside = entry("Dock, held: a window minimized to its own picture", () => <DockChoose minimizedAtStart={["messages-1"]} shownName="window-messages-1" />, SCREEN);

export const DockMinimizedIcon = entry("Dock, held: a window minimized to its app's icon", () => <DockChoose initial={{ minimized: "icon" }} minimizedAtStart={["messages-1"]} initialMenu="messages" />, SCREEN);

export const DockMenu = entry("Dock, held: an app's menu", () => <DockChoose initialMenu="messages" />, SCREEN);

export const DockSmall = entry("Dock, held: small, the longer mark, no tint", () => <DockChoose initial={{ size: "small", mark: "longer", tint: "plain" }} shownName="notes" />, SCREEN);

export const DockZoomed = entry("Dock, held: a zoomed window above the dock", () => <DockChoose zoomedAtStart="messages-1" />, SCREEN);

export const DockHidden = entry("Dock, held: hidden, a zoomed window to the edge", () => <DockChoose initial={{ presence: "hides" }} zoomedAtStart="messages-1" />, SCREEN);

export const DockCalled = entry("Dock, held: called over a zoomed window", () => <DockChoose initial={{ presence: "hides" }} zoomedAtStart="messages-1" isInitiallyCalled />, SCREEN);
