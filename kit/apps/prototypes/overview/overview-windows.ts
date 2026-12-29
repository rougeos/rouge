// The invented windows the overview is judged on (T801): four sets, and what each app's next window is
// called and where it opens. The names are made up.
import { t, type Text } from "@rouge-kit/intl";
import type { AppId } from "../dock/dock-apps.ts";
import { EMPTY, withWindow, type OpenWindow, type Rect, type World } from "./world.ts";

//
// Types.
//

export type SetId = "few" | "many" | "one" | "desktops";

type Line = readonly [app: AppId, title: Text, rect: Rect, desktop?: number];

//
// Constants.
//

export const SETS: { value: SetId; label: Text }[] = [
  { value: "few", label: t`Few` },
  { value: "many", label: t`Many` },
  { value: "one", label: t`Several of One App` },
  { value: "desktops", label: t`Several Desktops` },
];

const FEW: readonly Line[] = [
  ["files", t`Documents`, [96, 92, 820, 520]],
  ["browser", t`Train Times`, [420, 70, 940, 690]],
  ["messages", t`Jonah Becker`, [60, 300, 640, 480]],
  ["browser", t`Bread with Olives`, [520, 150, 860, 620]],
];

const MANY: readonly Line[] = [
  ...FEW,
  ["mail", t`Inbox`, [180, 60, 960, 640]],
  ["notes", t`Reading List`, [900, 420, 460, 380]],
  ["terminal", t`Home`, [40, 480, 620, 320]],
  ["calendar", t`December 2026`, [300, 110, 900, 660]],
  ["browser", t`Weather`, [640, 200, 720, 580]],
  ["files", t`Invoices`, [240, 360, 700, 430]],
  ["music", t`Albums`, [500, 90, 860, 560]],
  ["terminal", t`Server`, [720, 500, 640, 300]],
  ["notes", t`Packing`, [80, 120, 420, 500]],
  ["browser", t`Library Hours`, [340, 80, 900, 680]],
];

const ONE: readonly Line[] = [
  ["browser", t`Train Times`, [420, 70, 940, 690]],
  ["files", t`Documents`, [96, 92, 820, 520]],
  ["browser", t`Bread with Olives`, [520, 150, 860, 620]],
  ["browser", t`Weather`, [640, 200, 720, 580]],
  ["browser", t`Library Hours`, [340, 80, 900, 680]],
  ["notes", t`Reading List`, [900, 420, 460, 380]],
  ["browser", t`Garden Plan`, [200, 120, 980, 640]],
  ["browser", t`Night Sky`, [60, 60, 760, 700]],
  ["browser", t`Bus Map`, [460, 260, 800, 520]],
];

const DESKTOPS: readonly Line[] = [
  ["mail", t`Inbox`, [180, 60, 960, 640], 0],
  ["browser", t`Train Times`, [420, 70, 940, 690], 0],
  ["messages", t`Jonah Becker`, [60, 300, 640, 480], 0],
  ["files", t`Invoices`, [240, 360, 700, 430], 1],
  ["terminal", t`Home`, [40, 480, 620, 320], 1],
  ["terminal", t`Server`, [720, 500, 640, 300], 1],
  ["browser", t`Library Hours`, [340, 80, 900, 680], 1],
  ["notes", t`Packing`, [80, 120, 420, 500], 2],
  ["browser", t`Bread with Olives`, [520, 150, 860, 620], 2],
  ["browser", t`Garden Plan`, [200, 120, 980, 640], 2],
];

const LINES: Record<SetId, readonly Line[]> = { few: FEW, many: MANY, one: ONE, desktops: DESKTOPS };

//
// Functions.
//

export function worldOf(set: SetId): World {
  const lines = LINES[set];
  const windows = lines.map(([app, title, rect, desktop], i): OpenWindow => ({
    id: `${set}-${i}`, app, title, rect, desktop: desktop ?? 0, variant: lines.slice(0, i).filter(line => line[0] === app).length,
  }));
  return { ...windows.reduce(withWindow, EMPTY), desktop: 0 };
}

/** The app's next window, on the desktop in sight: `number` counts those opened by hand. */
export function nextWindow(world: World, app: AppId, name: Text, number: number): OpenWindow {
  const step = (number * 137) % 5;
  return { id: `opened-${number}`, app, title: t`${name}, New ${number}`, desktop: world.desktop, rect: [120 + step * 90, 60 + step * 34, 760, 540], variant: number + 3 };
}
