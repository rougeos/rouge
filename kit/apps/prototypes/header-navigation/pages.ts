// The made-up pages of a Settings-like window, for the header navigation's options (T545): areas
// in the sidebar, pages inside them and details inside those, as a tree (each page has one
// parent), so that a page's path is known from the page alone. Every name, address and app is
// invented.
import { keyboard, layoutGrid, monitor, volume2, wifi, type Icon } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { APP_SETS, type LauncherApp } from "../app-grid/apps.ts";

//
// Types.
//

export type PageRowData =
  | { readonly kind: "link"; readonly to: string; readonly detail: string | undefined }
  | { readonly kind: "value"; readonly label: string; readonly value: string }
  | { readonly kind: "switch"; readonly label: string; readonly isOn: boolean }
  | { readonly kind: "app"; readonly label: string; readonly app: LauncherApp; readonly value: string }
  | { readonly kind: "button"; readonly label: string; readonly button: string };

export interface PageGroupData {
  readonly title: string | undefined;
  readonly rows: readonly PageRowData[];
}

export interface Page {
  readonly id: string;
  readonly title: string;
  /** The page that holds it; none for an area. */
  readonly parent: string | undefined;
  readonly icon: Icon | undefined;
  readonly groups: readonly PageGroupData[];
}

//
// Constants.
//

const link = (to: string, detail?: string): PageRowData => ({ kind: "link", to, detail });
const value = (label: string, shown: string): PageRowData => ({ kind: "value", label, value: shown });
const toggle = (label: string, isOn: boolean): PageRowData => ({ kind: "switch", label, isOn });
const button = (label: string, pressed: string): PageRowData => ({ kind: "button", label, button: pressed });

const LONG_NETWORK = "Third Floor Meeting Rooms, East Wing, Guest Access for Visitors and Contractors";

const OTHER_NETWORKS = [
  "Corner Bakery", "Studio 4B", "Garden House", "Bus Stop Free", "Riverside 5G", "Blue Door", "Workshop", "Lantern",
  "North Tower", "Kiosk", "Harbor View", "Maple Street",
];

const APPS = [
  "Calendar", "Mail", "Messages", "Notes", "Photos", "Files", "Music", "Maps", "Weather", "Calculator", "Clock",
  "Browser", "Video Player", "Passwords", "Tasks", "Contacts", "Camera", "Books", "Podcasts", "Voice Memos",
];

// What each app sent over a network this month, the most first: a long, colorful page, so that the
// header can be judged with something scrolled under it.
const DATA_USED: readonly PageRowData[] = APP_SETS.everyday.apps.slice(0, 18).map((app, i) => ({ kind: "app", label: app.name, app, value: `${Math.round(940 / (i + 1))} MB` }));

const appId = (name: string) => `app-${name.toLowerCase().replace(/ /g, "-")}`;

const network = (id: string, name: string, address: string): readonly Page[] => [
  {
    id, title: name, parent: "wifi", icon: undefined, groups: [
      { title: undefined, rows: [toggle(t.string`Join Automatically`, true), toggle(t.string`Low Data Mode`, false)] },
      { title: t.string`Address`, rows: [value(t.string`IP Address`, address), value(t.string`Router`, address.replace(/\d+$/, "1")), link(`${id}-dns`, t.string`Automatic`)] },
      { title: t.string`Data Used This Month`, rows: DATA_USED },
      { title: undefined, rows: [button(t.string`Forget This Network`, t.string`Forget…`)] },
    ],
  },
  {
    id: `${id}-dns`, title: t.string`DNS Servers`, parent: id, icon: undefined, groups: [
      { title: undefined, rows: [toggle(t.string`Automatic`, true)] },
      { title: t.string`Servers`, rows: [value(t.string`First`, "9.9.9.9"), value(t.string`Second`, "149.112.112.112")] },
    ],
  },
];

const PAGE_LIST: readonly Page[] = [
  // Network.
  {
    id: "network", title: t.string`Network`, parent: undefined, icon: wifi, groups: [
      { title: undefined, rows: [link("wifi", "Home Network"), link("vpn", t.string`Not Connected`)] },
      { title: t.string`Sharing`, rows: [toggle(t.string`Share This Computer's Name`, true), toggle(t.string`Allow Incoming Connections`, false)] },
    ],
  },
  {
    id: "wifi", title: t.string`Wi‑Fi`, parent: "network", icon: undefined, groups: [
      { title: undefined, rows: [toggle(t.string`Wi‑Fi`, true), toggle(t.string`Ask to Join Networks`, false)] },
      { title: t.string`Known Networks`, rows: [link("net-home", t.string`Connected`), link("net-long"), link("net-cafe")] },
      { title: t.string`Other Networks`, rows: OTHER_NETWORKS.map((n) => value(n, t.string`Secured`)) },
    ],
  },
  ...network("net-home", "Home Network", "192.168.1.24"),
  ...network("net-long", LONG_NETWORK, "10.40.3.118"),
  ...network("net-cafe", "Café Corner", "172.16.0.52"),
  {
    id: "vpn", title: t.string`VPN`, parent: "network", icon: undefined, groups: [
      { title: undefined, rows: [value(t.string`Office`, t.string`Not Connected`), button(t.string`Add a Configuration`, t.string`Add…`)] },
    ],
  },
  // Displays.
  {
    id: "displays", title: t.string`Displays`, parent: undefined, icon: monitor, groups: [
      { title: undefined, rows: [link("display-builtin", t.string`Main`), link("display-studio", t.string`Extended`)] },
      { title: undefined, rows: [toggle(t.string`Night Light`, false), toggle(t.string`Adjust Brightness Automatically`, true)] },
    ],
  },
  {
    id: "display-builtin", title: t.string`Built-in Display`, parent: "displays", icon: undefined, groups: [
      { title: undefined, rows: [value(t.string`Resolution`, "1512 × 982"), value(t.string`Brightness`, "70%"), link("display-builtin-color", "Built-in Display P3")] },
    ],
  },
  {
    id: "display-builtin-color", title: t.string`Color Profile`, parent: "display-builtin", icon: undefined, groups: [
      { title: undefined, rows: ["Built-in Display P3", "sRGB", "Adobe RGB", "Grayscale"].map((p, i) => toggle(p, i === 0)) },
    ],
  },
  {
    id: "display-studio", title: t.string`Studio Monitor`, parent: "displays", icon: undefined, groups: [
      { title: undefined, rows: [value(t.string`Resolution`, "2560 × 1440"), value(t.string`Refresh Rate`, "120 Hz")] },
    ],
  },
  // Apps.
  {
    id: "apps", title: t.string`Apps`, parent: undefined, icon: layoutGrid, groups: [
      { title: t.string`Installed`, rows: APPS.map((a) => link(appId(a))) },
    ],
  },
  ...APPS.flatMap((name): readonly Page[] => [
    {
      id: appId(name), title: name, parent: "apps", icon: undefined, groups: [
        { title: undefined, rows: [link(`${appId(name)}-notifications`, t.string`On`), toggle(t.string`Open at Sign-In`, false)] },
        { title: t.string`Access`, rows: [toggle(t.string`Files`, true), toggle(t.string`Camera`, false), toggle(t.string`Microphone`, false)] },
        { title: undefined, rows: [value(t.string`Version`, "2.4"), value(t.string`Size`, "84 MB")] },
      ],
    },
    {
      id: `${appId(name)}-notifications`, title: t.string`Notifications`, parent: appId(name), icon: undefined, groups: [
        { title: undefined, rows: [toggle(t.string`Allow Notifications`, true), toggle(t.string`Play a Sound`, true), toggle(t.string`Show on the Lock Screen`, false)] },
      ],
    },
  ]),
  // Sound.
  {
    id: "sound", title: t.string`Sound`, parent: undefined, icon: volume2, groups: [
      { title: undefined, rows: [value(t.string`Output`, t.string`Speakers`), value(t.string`Input`, t.string`Built-in Microphone`), toggle(t.string`Play Sound on Startup`, true)] },
    ],
  },
  // Keyboard.
  {
    id: "keyboard", title: t.string`Keyboard`, parent: undefined, icon: keyboard, groups: [
      { title: undefined, rows: [link("shortcuts"), value(t.string`Key Repeat`, t.string`Fast`)] },
    ],
  },
  {
    id: "shortcuts", title: t.string`Shortcuts`, parent: "keyboard", icon: undefined, groups: [
      { title: undefined, rows: [link("shortcuts-screenshots", "5"), value(t.string`Windows`, "9"), value(t.string`Text`, "14")] },
    ],
  },
  {
    id: "shortcuts-screenshots", title: t.string`Screenshots`, parent: "shortcuts", icon: undefined, groups: [
      { title: undefined, rows: [value(t.string`The Whole Screen`, "⇧⌘3"), value(t.string`A Part of the Screen`, "⇧⌘4"), value(t.string`A Window`, "⇧⌘5")] },
    ],
  },
];

export const PAGES: Readonly<Record<string, Page>> = Object.fromEntries(PAGE_LIST.map((p) => [p.id, p]));

/** The areas, in the sidebar's order. */
export const AREAS: readonly Page[] = PAGE_LIST.filter((p) => p.parent === undefined);

/** A page's path: its area first, the page last. */
export function pathOf(id: string): readonly string[] {
  const parent = PAGES[id]?.parent;
  return parent === undefined ? [id] : [...pathOf(parent), id];
}

/** The pages whose title or one of whose rows matches what was typed, at most twelve. */
export function searchPages(query: string): readonly Page[] {
  const q = query.trim().toLowerCase();
  const matches = (p: Page) => p.title.toLowerCase().includes(q)
    || p.groups.some((g) => g.rows.some((r) => r.kind !== "link" && r.label.toLowerCase().includes(q)));
  return q === "" ? [] : PAGE_LIST.filter(matches).slice(0, 12);
}
