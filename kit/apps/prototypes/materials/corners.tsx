// Screen corners (T133): a look to try, not a decision. The whole desktop picture (wallpaper,
// top bar, windows, dock) clipped to a rounded rectangle with continuous-curvature corners, the
// windows' curve, and black outside them, as a laptop panel's bezel; the top bar adapts to the
// curve in one of three ways. On a real system the compositor would draw the corners above every
// surface (kit/docs/screen-corners.md); here it is a mask in the example. Square is the default,
// and with it the desktop is drawn exactly as before.
//
// The corner's curve is the renderer's continuous corner: at nominal radius r, a quarter
// superellipse |x|^n + |y|^n = 1, n = 2^1.5, of radius 1.25 r, from the corner's edges.
import type { ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl } from "@rouge-kit/components";
import { DESKTOP_H, DESKTOP_W, MENU_H, MaterialsDesktop, type BarFrame, type WindowPlaces } from "./desktop.tsx";

/** The screen's corner radius ("square": none, as today; "r16": 16 pt). */
export type CornerChoice = "square" | "r10" | "r16" | "r22";
/** The radius in points. */
export const cornerRadius = (c: CornerChoice) => (c === "square" ? 0 : Number(c.slice(1)));
/** How the top bar meets the corners: (a) its items clear the curve, the bar as today; (b) the
 *  bar as tall as the corner, its items on the corner's centre line; (c) a floating strip,
 *  concentric with the screen's corners. */
export type BarFit = "clear" | "centre" | "float";
/** What the picture shows: the windows where they start; dragged into the bottom corners;
 *  one filling the screen under the bar, with its own corners or with the screen's. */
export type CornerScene = "free" | "corners" | "fill-own" | "fill-screen";

export const CORNER_CHOICES: { value: CornerChoice; label: string }[] = [
  { value: "square", label: "Square" }, { value: "r10", label: "10" }, { value: "r16", label: "16" }, { value: "r22", label: "22" },
];
export const BAR_FITS: { value: BarFit; label: string }[] = [
  { value: "clear", label: "Items clear the curve" }, { value: "centre", label: "On the corner's centre" }, { value: "float", label: "Floating strip" },
];
export const CORNER_SCENES: { value: CornerScene; label: string }[] = [
  { value: "free", label: "Windows" }, { value: "corners", label: "In the corners" },
  { value: "fill-own", label: "Filling, own corners" }, { value: "fill-screen", label: "Filling, screen's corners" },
];

// The bar today: items 16 pt from its ends (px-4). The first item is the app's name (13 pt text,
// its line box 5.4 pt from the bar's top and bottom: 17 pt centred, rounded up), the last the
// window-material control (small, 20 pt), as measured in the inspect tree.
const BAR_PAD = 16;
const FIRST_ITEM_H = 17, LAST_ITEM_H = 20;
// The floating strip's gap to the screen's edges (top and sides), and so its radius: the
// screen's less the gap (concentric), no more than half its height.
const FLOAT_GAP = 6;
// A window's frame and its content card: their bottom curves reach 1.25 x 18 and 1.25 x 10 pt up
// (Window.tsx: rounded-window 18, the card 10 inset 8). A window that takes the screen's corners
// is drawn this much taller, so its own bottom corners fall below the screen and the screen's
// mask is what rounds it (a stand-in for a window frame with the screen's radius).
const FILL_PAST = 24;

const N = 2 ** 1.5;

/** The corner's curve, corner at the origin, the screen towards +x and +y: points from the
 *  vertical edge (0, 1.25 r) to the horizontal one (1.25 r, 0). */
export function cornerCurve(r: number, steps = 96): [number, number][] {
  const e = 1.25 * r;
  return Array.from({ length: steps + 1 }, (_, k) => {
    const t = (k / steps) * (Math.PI / 2);
    return [e - e * Math.cos(t) ** (2 / N), e - e * Math.sin(t) ** (2 / N)] as [number, number];
  });
}

/** Whether a point (corner frame) is on the screen, inside the curve. */
export function onScreen(r: number, x: number, y: number) {
  const e = 1.25 * r;
  if (x >= e || y >= e) return x >= 0 && y >= 0;
  if (x < 0 || y < 0) return false;
  return ((e - x) / e) ** N + ((e - y) / e) ** N <= 1;
}

/** Distance from a rectangle [x0, y0, x1, y1] (corner frame) to the curve; negative when a
 *  part of it is outside the screen. */
export function clearance(r: number, rect: [number, number, number, number]) {
  const [x0, y0, x1, y1] = rect;
  if (!onScreen(r, x0, y0)) return -1;
  let d = Infinity;
  for (const [px, py] of cornerCurve(r)) {
    const dx = Math.max(x0 - px, 0, px - x1), dy = Math.max(y0 - py, 0, py - y1);
    d = Math.min(d, Math.hypot(dx, dy));
  }
  return d;
}

/** The least distance from the screen's side at which an item `top` to `top + h` (points from
 *  the screen's top) clears the curve by its own distance from the top edge, and never less than
 *  `min` (the bar's own padding). */
export function clearInset(r: number, top: number, h: number, min: number) {
  if (r <= 0) return min;
  let x = min;
  while (clearance(r, [x, top, x + 40, top + h]) < top - 0.01) x += 0.25;
  return x;
}

/** The top bar's frame for a screen corner and a fit; undefined when square (the bar as today). */
export function barFrame(corner: CornerChoice, fit: BarFit): BarFrame | undefined {
  const r = cornerRadius(corner);
  if (r === 0) return undefined;
  if (fit === "float") {
    const h = MENU_H, w = DESKTOP_W - 2 * FLOAT_GAP;
    return { x: FLOAT_GAP, y: FLOAT_GAP, w, h, radius: Math.min(Math.max(r - FLOAT_GAP, 0), h / 2), ps: BAR_PAD, pe: BAR_PAD };
  }
  const h = fit === "centre" ? Math.max(MENU_H, 2 * r) : MENU_H;
  // (b) also starts the items no nearer the side than the corner's centre.
  const min = fit === "centre" ? Math.max(BAR_PAD, r) : BAR_PAD;
  const ps = clearInset(r, (h - FIRST_ITEM_H) / 2, FIRST_ITEM_H, min);
  const pe = clearInset(r, (h - LAST_ITEM_H) / 2, LAST_ITEM_H, min);
  return { x: 0, y: 0, w: DESKTOP_W, h, radius: 0, ps, pe };
}

/** The windows' places for a scene (undefined: where they start). */
export function scenePlaces(scene: CornerScene, frame: BarFrame | undefined): WindowPlaces | undefined {
  const below = frame ? frame.y + frame.h : MENU_H;
  switch (scene) {
    case "free": return undefined;
    // Dragged past the bottom corners: Files into the start corner, Messages into the end one.
    case "corners": return { files: { at: [-90, DESKTOP_H - 340] }, messages: { at: [DESKTOP_W - 560, DESKTOP_H - 330] } };
    case "fill-own": return { messages: { at: [0, below], w: DESKTOP_W, h: DESKTOP_H - below } };
    case "fill-screen": return { messages: { at: [0, below], w: DESKTOP_W, h: DESKTOP_H - below + FILL_PAST } };
  }
}

// The mask: whole class names per radius (Tailwind's rule), the renderer's continuous curve.
const Bezel = tiwi.view`relative bg-black`;
const Panel = tiwi.view`overflow-hidden corner-continuous ${{ r: { r10: "rounded-[10px]", r16: "rounded-[16px]", r22: "rounded-[22px]" } }}`;

/** `children` (a whole screen, `w` by `h`) clipped to the screen's corners, black outside. */
export function ScreenMask({ corner, w, h, children }: { corner: CornerChoice; w: number; h: number; children: ReactNode }) {
  if (corner === "square") return <>{children}</>;
  return (
    <Bezel testID="screen-bezel" style={{ w, h }}>
      <Panel $r={corner} testID="screen-panel" style={{ abs: [0, 0], w, h }}>{children}</Panel>
    </Bezel>
  );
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
  /** The windows follow the pointer on the interface thread (T135), or move through the app. */
  dragging?: Dragging;
  onDragging?: (v: Dragging) => void;
}

export type Dragging = "follows" | "app";
export const DRAGGING: { value: Dragging; label: string }[] = [{ value: "follows", label: "Follows the pointer" }, { value: "app", label: "Through the app" }];

/** The Materials desktop under the screen's corners, with the switches under it. */
export function CornersDesktop({ bar, corner, fit, scene, onCorner, onFit, onScene, dragging = "follows", onDragging }: CornersProps) {
  const frame = barFrame(corner, fit);
  const places = scenePlaces(scene, frame);
  return (
    <view className="flex flex-col gap-3">
      <ScreenMask corner={corner} w={DESKTOP_W} h={DESKTOP_H}>
        {/* A new case starts the windows over from its places. */}
        <MaterialsDesktop key={scene} bar={bar} barFrame={frame} windows={places} follow={dragging === "follows"} />
      </ScreenMask>
      <Controls>
        <Control>
          <Label>Screen corners</Label>
          <SegmentedControl options={CORNER_CHOICES} value={corner} onChange={onCorner} label="Screen corners" size="small" testID="corners-radius" />
        </Control>
        <Control>
          <Label>Top bar</Label>
          <SegmentedControl options={BAR_FITS} value={fit} onChange={onFit} label="Top bar" size="small" disabled={corner === "square"} testID="corners-bar" />
        </Control>
        <Control>
          <Label>Case</Label>
          <SegmentedControl options={CORNER_SCENES} value={scene} onChange={onScene} label="Case" size="small" testID="corners-case" />
        </Control>
        {onDragging && (
          <Control>
            <Label>Dragging</Label>
            <SegmentedControl options={DRAGGING} value={dragging} onChange={onDragging} label="Dragging" size="small" testID="desk-dragging" />
          </Control>
        )}
      </Controls>
    </view>
  );
}
