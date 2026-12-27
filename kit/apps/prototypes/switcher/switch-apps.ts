// The made-up apps and windows that the switcher's round is shown over (T2208). The names of
// documents and people are invented; the icons are the apps' own (kit/design/app-icons).
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { t, type Text } from "@rouge-kit/intl";
import {
  audioLines, bookA, calculator, camera, clock, cloudSun, crown, dices, fileText, hardDrive, languages, map, mic, penTool, radio, type,
  type Icon as IconData,
} from "@rouge-kit/icons";

//
// Types.
//

/** An app that does not answer (T662), or one that asks for the person (T511). */
export type SwitchMark = "stuck" | "asks";

export type SwitchHue = "blue" | "green" | "red" | "violet" | "teal" | "slate";

/** For a made-up app with no icon of its own: a glyph on a plain colored tile. */
export interface SwitchGlyph {
  readonly glyph: IconData;
  readonly hue: SwitchHue;
}

export interface SwitchWindow {
  readonly id: string;
  readonly title: Text;
  /** Its place on the desktop's area: start, top, width, height. */
  readonly rect: readonly [number, number, number, number];
  /** What a drawn window says; Files and Messages draw themselves. */
  readonly lines: readonly Text[];
}

export interface SwitchApp {
  readonly id: string;
  readonly name: Text;
  /** The path of its icon, or what a made-up app has instead. */
  readonly icon: string | SwitchGlyph;
  readonly desktop: 0 | 1;
  readonly mark: SwitchMark | undefined;
  /** The one used last comes first. */
  readonly windows: readonly SwitchWindow[];
}

//
// Constants.
//

// The bundle is built elsewhere: the icons are found from the folder the canvas was started in.
const KIT = (() => {
  for (let at = process.cwd(); ; at = dirname(at)) {
    const found = [at, join(at, "kit")].find(p => existsSync(join(p, "design", "app-icons")));
    if (found) {
      return found;
    }
    if (at === dirname(at)) {
      return "";
    }
  }
})();

const own = (icon: string) => join(KIT, "design", "app-icons", `com.rougeos.${icon}.svg`);

const app = (id: string, name: Text, icon: string, windows: readonly SwitchWindow[], desktop: 0 | 1 = 0): SwitchApp => (
  { id, name, icon: own(icon), desktop, mark: undefined, windows }
);

const one = (id: string, title: Text, rect: SwitchWindow["rect"], lines: readonly Text[] = []): SwitchWindow => ({ id, title, rect, lines });

// In the order they were last used: Messages is in front, Files behind it.
const ALL: readonly SwitchApp[] = [
  app("messages", t`Messages`, "Messages", [one("messages", t`Jonah Becker`, [520, 190, 820, 600])]),
  app("files", t`Files`, "Files", [one("files", t`Documents`, [60, 70, 860, 560])]),
  app("notes", t`Notes`, "Notes", [
    one("trip", t`Trip to Lisbon`, [250, 130, 560, 460], [t`Train on Friday, 8:05`, t`Two nights near the river`, t`Ask Ines about the museum`, t`Bring the small camera`]),
    one("shopping", t`Shopping`, [200, 100, 660, 520], [t`Coffee beans`, t`Lemons`, t`Bicycle lights`, t`Printer paper`, t`A birthday card for Sam`]),
  ]),
  app("mail", t`Mail`, "Mail", [one("mail", t`Inbox`, [180, 60, 900, 640], [t`Ines Duarte: Friday's tickets`, t`Sam Okafor: Re: the garden plan`, t`The library: two books are due`, t`Jonah Becker: photos from Sunday`])], 1),
  app("calendar", t`Calendar`, "Calendar", [one("calendar", t`December 2026`, [320, 90, 780, 600], [t`Monday 28: dentist, 9:30`, t`Wednesday 30: dinner at Sam's`, t`Friday 1: Lisbon`])]),
  app("browser", t`Browser`, "Browser", [one("browser", t`Train times`, [120, 40, 1100, 700], [t`Departures on Friday`, t`8:05, direct, 2 hours 50`, t`10:35, one change, 3 hours 20`])]),
  app("photos", t`Photos`, "Photos", [one("photos", t`Library`, [240, 110, 920, 620])]),
  app("music", t`Music`, "Music", [one("music", t`Albums`, [400, 150, 700, 500])]),
  app("videos", t`Videos`, "Videos", [one("videos", t`Library`, [350, 120, 760, 520])]),
  app("terminal", t`Terminal`, "Terminal", [one("terminal", t`Home`, [420, 200, 680, 440])]),
  app("settings", t`Settings`, "Settings", [one("settings", t`General`, [380, 100, 720, 560])]),
  app("software", t`Software`, "Store", [one("software", t`Discover`, [300, 80, 860, 600])]),
  app("passwords", t`Passwords`, "Passwords", [one("passwords", t`All Items`, [440, 130, 620, 520])]),
  app("agents", t`Agents`, "Agents", [one("agents", t`All Agents`, [280, 120, 840, 560])]),
];

// Past the fourteen apps that have an icon: made-up ones, each with a glyph and a window of its own.
const MORE: readonly (readonly [Text, IconData, SwitchHue, Text])[] = [
  [t`Calculator`, calculator, "slate", t`Calculator`],
  [t`Camera`, camera, "slate", t`Camera`],
  [t`Chess`, crown, "green", t`Game with Sam`],
  [t`Clock`, clock, "slate", t`World Clock`],
  [t`Dictionary`, bookA, "red", t`serendipity`],
  [t`Maps`, map, "green", t`Lisbon`],
  [t`Podcasts`, audioLines, "violet", t`Up Next`],
  [t`Radio`, radio, "red", t`Stations`],
  [t`Recorder`, mic, "red", t`Interview, part 2`],
  [t`Translator`, languages, "blue", t`Portuguese to English`],
  [t`Weather`, cloudSun, "blue", t`Lisbon, this week`],
  [t`Backgammon`, dices, "teal", t`New game`],
  [t`Drawing Board`, penTool, "violet", t`Garden plan`],
  [t`Font Viewer`, type, "slate", t`Inter Regular`],
  [t`Disk Usage`, hardDrive, "teal", t`Home folder`],
  [t`Office Text Documents`, fileText, "blue", t`Letter to the library`],
];

/** The first `count` apps. */
export const switchApps = (count: number): readonly SwitchApp[] => [
  ...ALL,
  ...MORE.map(([name, glyph, hue, title], i): SwitchApp => (
    { id: `more-${i}`, name, icon: { glyph, hue }, desktop: 0, mark: undefined, windows: [one(`more-${i}`, title, [300, 100, 700, 500])] }
  )),
].slice(0, count);
