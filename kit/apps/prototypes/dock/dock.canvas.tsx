// The dock as the owner settled it in its design round (T780, 2026-12-28), in the canvas only: made-up
// apps, windows, files and downloads, on a whole screen. The real one is built from it.
//
// "Choose" is live, with a switch for what a person can set. "What an icon can say" shows every state at
// once, "the folder card" an open folder in every state, "over every wallpaper" the icons on each tint.
// The other entries are the same screen held in one state, for pictures.
//
// Still open: the two folders' icons, stand-ins until T1907, with the bar of a download on them; the
// Settings icon (T2310); and how a window travels to the dock (T1941).
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { SCREEN_H, SCREEN_W } from "./dock-geometry.ts";
import { DockChoose } from "./dockChoose.tsx";
import { cardsSize, DockFolderCards, EVERYDAY, FEW, SCROLLED } from "./dockFolderCards.tsx";
import { DockStates } from "./dockStates.tsx";
import { DockWallpapers, WALLPAPERS_SIZE } from "./dockWallpapers.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Dock";
const SCREEN = { group: GROUP, size: [SCREEN_W + 48, SCREEN_H + 112] as [number, number], padding: 24, db: `${FILES}\n${MESSAGES}`, now: NOW };

//
// Entries.
//

export const DockChooseEntry = entry("Dock: choose", () => <DockChoose />, SCREEN);

export const DockStatesEntry = entry("Dock: what an icon can say", () => <DockStates />, { group: GROUP, size: [1168, 500], padding: 24, moving: true });

export const DockFolderFewEntry = entry("Dock: the folder card with few files", () => <DockFolderCards page={FEW} />, { group: GROUP, size: cardsSize(FEW), padding: 24 });

export const DockFolderCardsEntry = entry("Dock: the folder card", () => <DockFolderCards page={EVERYDAY} />, { group: GROUP, size: cardsSize(EVERYDAY), padding: 24 });

export const DockFolderEndEntry = entry("Dock: the folder card, scrolled down", () => <DockFolderCards page={SCROLLED} />, { group: GROUP, size: cardsSize(SCROLLED), padding: 24 });

export const DockWallpapersEntry = entry("Dock: over every wallpaper", () => <DockWallpapers />, { group: GROUP, size: WALLPAPERS_SIZE, padding: 24 });

export const DockFolderGrid = entry("Dock, held: a folder as a grid", () => <Preview><DockChoose initialFolder="downloads" /></Preview>, { ...SCREEN, moving: ["dock-panel-downloads"] });

export const DockFolderSingle = entry("Dock, held: a folder with one file", () => <Preview><DockChoose initialFolder="invoices" /></Preview>, { ...SCREEN, moving: ["dock-panel-invoices"] });

export const DockFolderList = entry("Dock, held: a folder as a list", () => <Preview><DockChoose initial={{ folder: "list" }} initialFolder="downloads" /></Preview>, SCREEN);

export const DockMinimizedBeside = entry("Dock, held: a minimized window", () => <DockChoose minimizedAtStart={["messages-1"]} shownName="window-messages-1" />, SCREEN);

export const DockMenu = entry("Dock, held: an app's menu", () => <DockChoose initialMenu="messages" />, SCREEN);

export const DockSmall = entry("Dock, held: small", () => <DockChoose initial={{ size: "small" }} shownName="notes" />, SCREEN);

export const DockZoomed = entry("Dock, held: a zoomed window above the dock", () => <DockChoose zoomedAtStart="messages-1" />, SCREEN);

export const DockHidden = entry("Dock, held: hidden, a zoomed window to the edge", () => <DockChoose initial={{ presence: "hides" }} zoomedAtStart="messages-1" />, SCREEN);

export const DockCalled = entry("Dock, held: called over a zoomed window", () => <DockChoose initial={{ presence: "hides" }} zoomedAtStart="messages-1" isInitiallyCalled />, SCREEN);
