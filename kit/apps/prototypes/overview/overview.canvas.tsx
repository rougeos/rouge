// An overview of every open window (T801), for the owner to judge two things: that an app's windows are
// seen as belonging together, and that things stay where they were. Invented windows, in the canvas only.
//
// "Choose" is live. The button or O shows and hides the overview. Pressing an app in the dock opens one
// more window of it, pressing a window goes to it, a window's red button closes it, and a line counts
// the windows that the last change moved; a dashed outline shows where each of them was. "Laid Out Anew"
// is what macOS and GNOME do, to compare with. "A and B side by side" is the two over the same windows,
// and the other entries are one screen held in one state, at its full size, for pictures.
//
// The study, and what is open: kit/design/window-overview.md.
import { entry } from "@rouge-kit/canvas";
import { SCREEN_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { OverviewChoose } from "./overviewChoose.tsx";
import { OverviewCompare } from "./overviewCompare.tsx";
import type { LayoutId } from "./overviewLayout.ts";
import type { OverviewStart } from "./useOverview.ts";

//
// Constants.
//

const SCREEN = { group: "Prototypes/Overview", size: [SCREEN_W + 48, SCREEN_H + 112] as [number, number], padding: 24, keywords: ["mission control", "expose", "window overview"] };

// The two entries for the preview's window: whole in its 1050 points at 100%.
const TO_JUDGE = { ...SCREEN, size: [984, 708] as [number, number], padding: 12 };
const BESIDE = { ...SCREEN, size: [984, 344] as [number, number], padding: 8 };

const held = (title: string, layout: LayoutId, rest: Omit<OverviewStart, "layout" | "isOpen">) => entry(title, () => <OverviewChoose start={{ layout, isOpen: true, ...rest }} />, SCREEN);

//
// Entries.
//

export const OverviewChooseEntry = entry("Overview: choose", () => <OverviewChoose start={{ layout: "places", set: "many", isOpen: true }} />, TO_JUDGE);
export const OverviewBeside = entry("Overview: A and B side by side", () => <OverviewCompare />, BESIDE);

export const PlacesFew = held("Overview, A: few windows", "places", { set: "few" });
export const PlacesMany = held("Overview, A: many windows", "places", { set: "many" });
export const PlacesOne = held("Overview, A: several of one app", "places", { set: "one" });
export const PlacesDesktops = held("Overview, A: several desktops", "places", { set: "desktops" });
export const PlacesOpened = held("Overview, A: one window opened", "places", { set: "few", opened: ["notes"] });
export const PlacesClosed = held("Overview, A: two windows closed", "places", { set: "many", closed: ["many-1", "many-4"] });
export const PlacesGrown = held("Overview, A: a ninth app opened", "places", { set: "many", opened: ["settings"] });

export const ColumnsFew = held("Overview, B: few windows", "columns", { set: "few" });
export const ColumnsMany = held("Overview, B: many windows", "columns", { set: "many" });
export const ColumnsOne = held("Overview, B: several of one app", "columns", { set: "one" });
export const ColumnsDesktops = held("Overview, B: several desktops", "columns", { set: "desktops" });
export const ColumnsOpened = held("Overview, B: one window opened", "columns", { set: "few", opened: ["notes"] });
export const ColumnsClosed = held("Overview, B: two windows closed", "columns", { set: "many", closed: ["many-1", "many-4"] });

export const AnewFew = held("Overview, anew: few windows", "anew", { set: "few" });
export const AnewMany = held("Overview, anew: many windows", "anew", { set: "many" });
export const AnewOne = held("Overview, anew: several of one app", "anew", { set: "one" });
export const AnewDesktops = held("Overview, anew: several desktops", "anew", { set: "desktops" });
export const AnewOpened = held("Overview, anew: one window opened", "anew", { set: "few", opened: ["notes"] });
export const AnewClosed = held("Overview, anew: two windows closed", "anew", { set: "many", closed: ["many-1", "many-4"] });
