// The areas of Settings, as the owner approved them (T372; the map of areas is in
// kit/apps/prototypes/settings/AREAS.md). An area is added here, with its tabs, and what its
// pages draw in settings.tsx. Only what has something behind it is listed: nothing is drawn that does nothing.
//
// A `Page` is what a link names and what the window keeps over a restart. They are the names that an
// older Settings saved too, so that it still opens the page it knows.
import { appearanceGlyph, bluetoothGlyph, handGlyph, keyboardGlyph, powerGlyph } from "./glyphs.ts";
import { globe, layoutGrid, user, volume2, wifi, type Icon } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import type { SidebarHue } from "@rouge-kit/components";

//
// Types.
//

export type Page =
  | "account" | "password" | "environments" | "wifi" | "bluetooth" | "sound" | "keyboard" | "general" | "permissions" | "battery"
  | "appearance" | "wallpaper" | "language" | "time";

/** A part of a page that has a tab of its own beside the page's first. */
export type Part = "health" | "sleep";

export type AreaId =
  | "account" | "network" | "devices" | "appearance" | "sound" | "input" | "apps" | "privacy" | "power" | "language";

/** Where the window is. */
export interface Place {
  readonly page: Page;
  readonly part?: Part;
  /** An environment gone into from the list of them. Not kept over a restart. */
  readonly environment?: string;
}

/** What decides which parts are there. */
export interface Facts {
  /** False only where the computer is known to have no battery. */
  readonly hasBattery: boolean;
  readonly hasBatteryHealth: boolean;
  readonly hasDevMode: boolean;
  /** The account's type has been read. */
  readonly isAccountKnown: boolean;
}

export type TabId =
  | "you" | "environments" | "usage" | "health" | "sleep" | "theme" | "wallpaper" | "language" | "time" | "only";

export interface Tab {
  readonly id: TabId;
  readonly title: Text;
  readonly page: Page;
  readonly part?: Part;
  /** The names a person finds it by, its own first. */
  readonly words: readonly Text[];
  /** Absent: the tab is not there. */
  readonly isThere?: (facts: Facts) => boolean;
}

/** A page a step in from an area's first tab: it has the header's way back and no tab. */
export interface Step {
  readonly page: Page;
  readonly title: Text;
  readonly words: readonly Text[];
}

export interface Area {
  readonly id: AreaId;
  readonly title: Text;
  /** Its name where the computer has no battery. */
  readonly titleWithoutBattery?: Text;
  readonly icon: Icon;
  readonly hue: SidebarHue;
  /** The person's own: their initials stand where the tile is. */
  readonly isOwnAccount?: boolean;
  readonly tabs: readonly Tab[];
  readonly steps?: readonly Step[];
}

/** A place that a search leads to. */
export interface Destination {
  readonly area: AreaId;
  readonly place: Place;
  readonly words: readonly Text[];
}

//
// Constants.
//

const hasBattery = (facts: Facts) => facts.hasBattery;

/** The areas, in the sidebar's order and groups. */
export const AREA_GROUPS: readonly (readonly Area[])[] = [
  [
    {
      id: "account", title: t`Account`, icon: user, hue: "silver", isOwnAccount: true,
      tabs: [
        { id: "you", title: t`You`, page: "account", words: [t`Account`, t`Account Type`, t`Developer Mode`] },
        {
          id: "environments", title: t`Environments`, page: "environments", isThere: facts => facts.hasDevMode,
          words: [t`Environments`, t`Development Environments`, t`Terminal`, t`Linked Apps`, t`Base Image`],
        },
      ],
      steps: [{ page: "password", title: t`Password`, words: [t`Password`, t`Change My Password`, t`Change Password`, t`Account`, t`Sign In`] }],
    },
  ],
  [
    {
      id: "network", title: t`Network`, icon: wifi, hue: "blue",
      tabs: [{ id: "only", title: t`Wi-Fi`, page: "wifi", words: [t`Wi-Fi`, t`WiFi`, t`Wireless`, t`Network`, t`Internet`] }],
    },
    {
      id: "devices", title: t`Devices`, icon: bluetoothGlyph, hue: "blue",
      tabs: [{ id: "only", title: t`Bluetooth`, page: "bluetooth", words: [t`Bluetooth`, t`Devices`, t`Paired Devices`] }],
    },
  ],
  [
    {
      id: "appearance", title: t`Appearance`, icon: appearanceGlyph, hue: "graphite",
      // The tab Dock & Windows comes here (T3184).
      tabs: [
        {
          id: "theme", title: t`Theme`, page: "appearance",
          words: [t`Theme`, t`Light or Dark`, t`Dark Mode`, t`Accent Color`, t`Color`, t`Match Wallpaper`],
        },
        { id: "wallpaper", title: t`Wallpaper`, page: "wallpaper", words: [t`Wallpaper`, t`Background`, t`Desktop Picture`] },
      ],
    },
    {
      id: "sound", title: t`Sound`, icon: volume2, hue: "pink",
      tabs: [{ id: "only", title: t`Sound`, page: "sound", words: [t`Sound`, t`Output`, t`Volume`, t`Mute`] }],
    },
    {
      id: "input", title: t`Keyboard & Mouse`, icon: keyboardGlyph, hue: "graphite",
      tabs: [{ id: "only", title: t`Keyboard`, page: "keyboard", words: [t`Keyboard`, t`Layout`, t`Typing`, t`Input Methods`, t`Language`] }],
    },
  ],
  [
    {
      id: "apps", title: t`Apps`, icon: layoutGrid, hue: "indigo",
      tabs: [{ id: "only", title: t`Apps`, page: "general", words: [t`General`, t`Apps`, t`Open Apps Again When You Sign In`] }],
    },
    {
      id: "privacy", title: t`Privacy`, icon: handGlyph, hue: "blue",
      tabs: [{
        id: "only", title: t`Privacy`, page: "permissions",
        words: [t`App Permissions`, t`Privacy`, t`Microphone`, t`Confirm Identity`, t`Ask you to confirm it’s you`],
      }],
    },
  ],
  [
    {
      id: "power", title: t`Battery`, titleWithoutBattery: t`Power`, icon: powerGlyph, hue: "green",
      tabs: [
        { id: "usage", title: t`Usage`, page: "battery", words: [t`Battery`, t`Power`, t`Charge`] },
        { id: "health", title: t`Health`, page: "battery", part: "health", words: [t`Health`], isThere: facts => facts.hasBattery && facts.hasBatteryHealth },
        { id: "sleep", title: t`Sleep`, page: "battery", part: "sleep", words: [t`Sleep`], isThere: hasBattery },
      ],
    },
  ],
  [
    {
      id: "language", title: t`Language & Time`, icon: globe, hue: "sea",
      tabs: [
        {
          id: "language", title: t`Language`, page: "language",
          words: [t`Language`, t`Other Languages`, t`Region`, t`Formats`, t`Date Format`, t`Number Format`],
        },
        { id: "time", title: t`Time`, page: "time", words: [t`Time`, t`Date`, t`Time Zone`, t`Clock`] },
      ],
    },
  ],
];

const ALL: readonly Area[] = AREA_GROUPS.flat();

//
// Functions.
//

export const PAGES: readonly Page[] = ALL.flatMap(area => [...area.tabs.map(tab => tab.page), ...(area.steps ?? []).map(step => step.page)])
  .filter((page, at, all) => all.indexOf(page) === at);

export function areaOf(page: Page): Area {
  return ALL.find(area => area.tabs.some(tab => tab.page === page) || area.steps?.some(step => step.page === page))!;
}

export function areaById(id: AreaId): Area {
  return ALL.find(area => area.id === id)!;
}

export function titleOfArea(area: Area, facts: Facts): Text {
  return !facts.hasBattery && area.titleWithoutBattery ? area.titleWithoutBattery : area.title;
}

/** The tabs an area draws: none where it has one part. */
export function tabsOf(area: Area, facts: Facts): readonly Tab[] {
  const there = area.tabs.filter(tab => tab.isThere?.(facts) ?? true);
  return there.length > 1 ? there : [];
}

/** The place drawn for a kept one: a part that is not there (or not yet known to be) gives way to its
 *  area's first tab. The kept one stays as it is, and shows again when its part comes. */
export function shownPlace(place: Place, facts: Facts): Place {
  const area = areaOf(place.page);
  const tab = area.tabs.find(one => one.page === place.page && one.part === place.part);
  if (tab?.isThere && !tab.isThere(facts)) {
    return { page: area.tabs[0]!.page };
  }
  return place;
}

/** The tab a place is on; none for a step in. */
export function tabOf(place: Place): TabId | undefined {
  return areaOf(place.page).tabs.find(tab => tab.page === place.page && tab.part === place.part)?.id;
}

/** Every place search can lead to, in the sidebar's order. A part that is not there has its words on
 *  the area's first tab, where the page that holds everything is. */
export function destinations(facts: Facts, current: Page): readonly Destination[] {
  return ALL.flatMap(area => {
    const [first, ...rest] = area.tabs;
    const isThere = (tab: Tab) => tab.isThere?.(facts) ?? true;
    const folded = rest.filter(tab => tab.page === first!.page && !isThere(tab)).flatMap(tab => tab.words);
    const tabs = area.tabs.filter(tab => isThere(tab)
      // Its account is not listed before its type is known, unless it is on show.
      && (tab.page !== "account" || facts.isAccountKnown || current === "account"));
    return [
      ...tabs.map(tab => ({
        area: area.id,
        place: { page: tab.page, part: tab.part },
        words: [...(tab === first ? [titleOfArea(area, facts), ...folded] : []), ...tab.words],
      })),
      ...(area.steps ?? []).map(step => ({ area: area.id, place: { page: step.page }, words: step.words })),
    ];
  });
}
