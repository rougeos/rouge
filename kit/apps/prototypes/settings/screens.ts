// The screens the prototype makes up (T372): what is known of one, and one, two or three of them
// connected.

export type Rotation = 0 | 90 | 180 | 270;

export interface ScreenInfo {
  readonly id: string;
  readonly name: string;
  readonly kind: "laptop" | "monitor";
  /** The screen in points at each size it offers, from larger text to more space. */
  readonly sizes: readonly { readonly w: number; readonly h: number }[];
  readonly defaultStep: number;
  readonly step: number;
  readonly rotation: Rotation;
  readonly x: number;
  readonly y: number;
}

const BUILT_IN: ScreenInfo = {
  id: "built-in", name: "Built-in Screen", kind: "laptop", defaultStep: 2, step: 2, rotation: 0, x: 0, y: 0,
  sizes: [{ w: 1210, h: 786 }, { w: 1344, h: 873 }, { w: 1512, h: 982 }, { w: 1728, h: 1122 }, { w: 2016, h: 1309 }],
};
const DESK: ScreenInfo = {
  id: "desk", name: "27-inch Monitor", kind: "monitor", defaultStep: 2, step: 2, rotation: 0, x: 1512, y: -229,
  sizes: [{ w: 1920, h: 1080 }, { w: 2194, h: 1234 }, { w: 2560, h: 1440 }, { w: 3072, h: 1728 }, { w: 3840, h: 2160 }],
};
const SIDE: ScreenInfo = {
  id: "side", name: "24-inch Monitor", kind: "monitor", defaultStep: 2, step: 2, rotation: 90, x: 4072, y: -469,
  sizes: [{ w: 1280, h: 800 }, { w: 1536, h: 960 }, { w: 1920, h: 1200 }],
};

export const ONE_SCREEN: readonly ScreenInfo[] = [BUILT_IN];
export const TWO_SCREENS: readonly ScreenInfo[] = [BUILT_IN, DESK];
export const THREE_SCREENS: readonly ScreenInfo[] = [BUILT_IN, DESK, SIDE];
