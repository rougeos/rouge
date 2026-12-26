// The desktops of the drawn screen, made up. Each has colors of its own, so that a change of desktop
// is seen.

export type WindowKind = "text" | "list" | "tiles" | "terminal";

export type Tint = "sky" | "emerald" | "amber" | "violet";

export interface DrawnWindow {
  readonly title: string;
  readonly kind: WindowKind;
  /** From the desktop's own corner, under the bar. */
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

export interface DrawnDesktop {
  readonly tint: Tint;
  /** The app whose window is in front, as the bar names it. */
  readonly app: string;
  /** From the back to the front. */
  readonly windows: readonly DrawnWindow[];
}

export const DESKTOPS: readonly DrawnDesktop[] = [
  {
    tint: "sky",
    app: "Notes",
    windows: [
      { title: "Library", kind: "list", x: 40, y: 32, width: 340, height: 300 },
      { title: "Coast survey", kind: "text", x: 300, y: 82, width: 460, height: 350 },
    ],
  },
  {
    tint: "violet",
    app: "Terminal",
    windows: [
      { title: "Drawings", kind: "tiles", x: 60, y: 26, width: 420, height: 320 },
      { title: "build", kind: "terminal", x: 420, y: 162, width: 440, height: 280 },
    ],
  },
  {
    tint: "amber",
    app: "Mail",
    windows: [
      { title: "Inbox", kind: "list", x: 90, y: 32, width: 720, height: 410 },
    ],
  },
];
