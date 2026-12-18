// Screen corners (T133) on the Materials desktop: the switches under the desktop, and the cases
// that show what else meets the corners. The corners, the mask and the top bar's fits are shared
// with the Desktop prototype's entry (desktop/screen-corners.tsx); square is the default, and with
// it the desktop is drawn exactly as before.
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl } from "@rouge-kit/components";
import { DESKTOP_H, DESKTOP_W, MENU_H, MaterialsDesktop, useDesktopSwitches, type WindowPlaces } from "./desktop.tsx";
import { BAR_FITS, CORNER_CHOICES, ScreenMask, barFrame, type BarFit, type BarFrame, type BarMetrics, type CornerChoice } from "../desktop/screen-corners.tsx";

export { BAR_FITS, CORNER_CHOICES, ScreenMask, barFrame, cornerRadius, type BarFit, type BarFrame, type CornerChoice } from "../desktop/screen-corners.tsx";

/** What the picture shows: the windows where they start; dragged up to the bar into the top
 *  start corner; dragged into the bottom corners; one filling the screen under the bar, with its
 *  own corners or with the screen's. */
export type CornerScene = "free" | "top" | "corners" | "fill-own" | "fill-screen";

export const CORNER_SCENES: { value: CornerScene; label: string }[] = [
  { value: "free", label: "Windows" }, { value: "top", label: "Up at the bar" }, { value: "corners", label: "In the corners" },
  { value: "fill-own", label: "Filling, own corners" }, { value: "fill-screen", label: "Filling, screen's corners" },
];

// The bar today: items 16 pt from its ends (px-4). The first item is the app's name (13 pt text,
// its line box 5.4 pt from the bar's top and bottom: 17 pt centred, rounded up), the last the
// window-material control (small, 20 pt), as measured in the inspect tree.
export const MATERIALS_BAR: BarMetrics = { w: DESKTOP_W, h: MENU_H, pad: 16, firstH: 17, lastH: 20 };
// A window's frame and its content card: their bottom curves reach 1.25 x 18 and 1.25 x 10 pt up
// (windowFrame.tsx and windowContent.tsx: rounded-window 18, the card 10 inset 8). A window that takes the screen's corners
// is drawn this much taller, so its own bottom corners fall below the screen and the screen's
// mask is what rounds it (a stand-in for a window frame with the screen's radius).
const FILL_PAST = 24;

/** The windows' places for a scene (undefined: where they start). */
export function scenePlaces(scene: CornerScene, frame: BarFrame | undefined): WindowPlaces | undefined {
  const below = frame ? frame.y + frame.h : MENU_H;
  switch (scene) {
    case "free": return undefined;
    // Dragged up as far as the bar lets it and past the start edge.
    case "top": return { files: { at: [-40, below] } };
    // Dragged past the bottom corners: Files into the start corner, Messages into the end one.
    case "corners": return { files: { at: [-90, DESKTOP_H - 340] }, messages: { at: [DESKTOP_W - 560, DESKTOP_H - 330] } };
    case "fill-own": return { messages: { at: [0, below], w: DESKTOP_W, h: DESKTOP_H - below } };
    case "fill-screen": return { messages: { at: [0, below], w: DESKTOP_W, h: DESKTOP_H - below + FILL_PAST } };
  }
}

const Controls = tiwi.view`flex flex-row flex-wrap items-center gap-4`;
const Control = tiwi.view`flex flex-row items-center gap-2`;
const Label = tiwi.text`text-xs text-secondary`;

export interface CornersProps {
  /** The menu bar's and the dock's paint. */
  bar?: Record<string, unknown>;
  corner: CornerChoice;
  fit: BarFit;
  scene: CornerScene;
  onCorner: (v: CornerChoice) => void;
  onFit: (v: BarFit) => void;
  onScene: (v: CornerScene) => void;
}

/** How the windows move (T135, docs/drags.md): following the pointer on the interface thread (the
 *  default), or only through the app's answer. */
const DRAGGING: { value: "follows" | "app"; label: string }[] = [{ value: "follows", label: "Follows the pointer" }, { value: "app", label: "Through the app" }];

/** The Materials desktop under the screen's corners, with the switches under it. */
export function CornersDesktop({ bar, corner, fit, scene, onCorner, onFit, onScene }: CornersProps) {
  const frame = barFrame(corner, fit, MATERIALS_BAR);
  const places = scenePlaces(scene, frame);
  // Held here, not in the desktop: a new case draws the desktop again from scratch, and a new
  // corner can too (the mask around it comes and goes), and the other switches must stay.
  const switches = useDesktopSwitches();
  return (
    <view className="flex flex-col gap-3">
      <ScreenMask corner={corner} w={DESKTOP_W} h={DESKTOP_H}>
        {/* A new case starts the windows over from its places. */}
        <MaterialsDesktop key={scene} bar={bar} barFrame={frame} windows={places} switches={switches} />
      </ScreenMask>
      <Controls>
        <Control>
          <Label>Screen corners</Label>
          <SegmentedControl options={CORNER_CHOICES} value={corner} onChange={onCorner} label="Screen corners" size="small" testID="corners-radius" />
        </Control>
        <Control>
          <Label>Top bar</Label>
          <SegmentedControl options={BAR_FITS} value={fit} onChange={onFit} label="Top bar" size="small" isDisabled={corner === "square"} testID="corners-bar" />
        </Control>
        <Control>
          <Label>Case</Label>
          <SegmentedControl options={CORNER_SCENES} value={scene} onChange={onScene} label="Case" size="small" testID="corners-case" />
        </Control>
        <Control>
          <Label>Dragging</Label>
          <SegmentedControl options={DRAGGING} value={switches.follow ? "follows" : "app"} onChange={(v) => switches.setFollow(v === "follows")}
            label="Dragging" size="small" testID="desk-dragging" />
        </Control>
      </Controls>
    </view>
  );
}
