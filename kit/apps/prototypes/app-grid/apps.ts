// The app grid's made-up apps (T204): three sets for the candidates to be judged with, a new
// machine's dozen, an everyday machine's forty or so and a loaded one's hundred and fifty. We have
// no app icons yet, so every app is a glyph of our icon set on a colored tile. The names are
// invented; none is a real product. Also the plain filter the candidates use for typing: it
// matches the start of any word of a name, as Launchpad and macOS 26's Apps view do. It is not
// the quick launcher's search (T143), which ranks and reaches beyond apps.
import type { Icon as IconData } from "@rouge-kit/icons";
import {
  aperture, appWindow, atom, banknote, bookOpen, bot, boxes, brush, bus, calculator, calendar, camera, chartLine,
  chessKnight, clapperboard, clock, cloudSun, code, compass, contact, cpu, database, dices, disc3, download, drama,
  dumbbell, fileMusic, fileSpreadsheet, fileText, film, flaskConical, folder, gamepad2, gitBranch, globe, graduationCap,
  guitar, hammer, hardDrive, headphones, heartPulse, image, inbox, keyRound, keyboardMusic, landmark, languages,
  layers, leaf, listTodo, mail, map, mapPin, messageCircle, mic, microscope, monitor, mountain, newspaper,
  notebookPen, packageOpen, palette, penTool, piggyBank, pizza, plane, presentation, printer, puzzle, qrCode,
  radio, receipt, rocket, rss, scanLine, server, settings, shapes, shield, shoppingBag, sprout, star, stethoscope,
  stickyNote, sunMedium, telescope, terminal, thermometer, ticket, trainFront, trophy, tv, type, users, utensils,
  video, wallet, wrench,
} from "@rouge-kit/icons";

//
// Types.
//

/** A tile's color. */
export type Tint = "blue" | "green" | "red" | "orange" | "yellow" | "purple" | "pink" | "teal" | "indigo" | "gray";

/** The automatic categories (the App Library's and macOS 26's set, less Social, plus System). */
export type Category = "system" | "productivity" | "creativity" | "media" | "reading" | "games" | "utilities" | "development";

export interface LauncherApp {
  readonly id: string;
  readonly name: string;
  readonly icon: IconData;
  readonly tint: Tint;
  readonly category: Category;
}

/** A group in the grid: a folder made by the system (Utilities) or, if they are kept, by the user. */
export interface LauncherFolder {
  readonly id: string;
  readonly name: string;
  readonly apps: readonly LauncherApp[];
}

/** One cell of the grid. */
export type GridItem =
  | { readonly kind: "app"; readonly app: LauncherApp }
  | { readonly kind: "folder"; readonly folder: LauncherFolder };

export type AppSetId = "new" | "everyday" | "loaded";

export interface AppSet {
  readonly id: AppSetId;
  /** Its name in the canvas's switch. */
  readonly label: string;
  /** Every app, alphabetical: what the list and the filter read. */
  readonly apps: readonly LauncherApp[];
  /** The grid's cells, in order: apps and groups. */
  readonly items: readonly GridItem[];
}

//
// Constants.
//

const app = (id: string, name: string, icon: IconData, tint: Tint, category: Category): LauncherApp => ({ id, name, icon, tint, category });

/** The system's own apps (spec 17's starting apps, with Settings, Terminal and Software). */
const SYSTEM: readonly LauncherApp[] = [
  app("files", "Files", folder, "blue", "system"),
  app("settings", "Settings", settings, "gray", "system"),
  app("browser", "Browser", globe, "indigo", "system"),
  app("mail", "Mail", mail, "blue", "productivity"),
  app("calendar", "Calendar", calendar, "red", "productivity"),
  app("messages", "Messages", messageCircle, "green", "productivity"),
  app("photos", "Photos", image, "orange", "media"),
  app("notes", "Notes", notebookPen, "yellow", "productivity"),
  app("videos", "Videos", film, "purple", "media"),
  app("passwords", "Passwords", keyRound, "teal", "utilities"),
  app("terminal", "Terminal", terminal, "gray", "development"),
  app("software", "Software", packageOpen, "blue", "system"),
];

/** What an everyday machine adds: thirty more, a long name among them. */
const EVERYDAY: readonly LauncherApp[] = [
  app("agents", "Agents", bot, "purple", "productivity"),
  app("calculator", "Calculator", calculator, "orange", "utilities"),
  app("clock", "Clock", clock, "gray", "utilities"),
  app("weather", "Weather", cloudSun, "blue", "reading"),
  app("maps", "Maps", map, "green", "reading"),
  app("contacts", "Contacts", contact, "gray", "productivity"),
  app("music", "Music", fileMusic, "pink", "media"),
  app("podcasts", "Podcasts", mic, "purple", "media"),
  app("books", "Books", bookOpen, "orange", "reading"),
  app("news", "News", newspaper, "red", "reading"),
  app("camera", "Camera", camera, "gray", "media"),
  app("screenshot", "Screenshot", scanLine, "gray", "utilities"),
  app("disks", "Disks", hardDrive, "gray", "utilities"),
  app("monitor", "System Monitor", cpu, "green", "utilities"),
  app("printers", "Printers", printer, "gray", "utilities"),
  app("fonts", "Fonts", type, "gray", "utilities"),
  app("sketchpad", "Sketchpad", penTool, "pink", "creativity"),
  app("tessera", "Tessera Slides", presentation, "orange", "productivity"),
  app("ledger", "Ledgerline Sheets", fileSpreadsheet, "green", "productivity"),
  app("quill", "Quill Writer", fileText, "blue", "productivity"),
  app("tasks", "Tasks", listTodo, "yellow", "productivity"),
  app("chessboard", "Chessboard", chessKnight, "gray", "games"),
  app("solitaire", "Solitaire Deluxe", dices, "green", "games"),
  app("kestrel", "Kestrel Code", code, "indigo", "development"),
  app("gitkeeper", "Gitkeeper", gitBranch, "orange", "development"),
  app("darkroom", "Darkroom", aperture, "gray", "creativity"),
  app("budget", "Pemberton Household Accounts and Budget Planner", piggyBank, "teal", "productivity"),
  app("recipes", "Recipe Box", utensils, "red", "reading"),
  app("translate", "Translate", languages, "blue", "utilities"),
  app("stickies", "Stickies", stickyNote, "yellow", "productivity"),
];

/** The loaded machine's long tail: made-up names, a prefix with a kind of app. */
const PREFIXES = ["Atlas", "Cobalt", "Ember", "Harbor", "Juniper", "Lumen", "Maple", "Nimbus", "Orbit", "Quartz", "Tidal"];
const KINDS: readonly { readonly word: string; readonly icon: IconData; readonly tint: Tint; readonly category: Category }[] = [
  { word: "Painter", icon: palette, tint: "pink", category: "creativity" },
  { word: "Tracker", icon: chartLine, tint: "green", category: "productivity" },
  { word: "Arcade", icon: gamepad2, tint: "purple", category: "games" },
  { word: "Radio", icon: radio, tint: "orange", category: "media" },
  { word: "Reader", icon: rss, tint: "orange", category: "reading" },
  { word: "Mixer", icon: keyboardMusic, tint: "indigo", category: "media" },
  { word: "Vault", icon: shield, tint: "teal", category: "utilities" },
  { word: "Notebook", icon: notebookPen, tint: "yellow", category: "productivity" },
  { word: "Builder", icon: hammer, tint: "gray", category: "development" },
  { word: "Explorer", icon: compass, tint: "blue", category: "reading" },
];

/** A few dozen single names, so that the long tail does not all read alike. */
const SINGLES: readonly LauncherApp[] = [
  app("abacus", "Abacus", calculator, "gray", "utilities"),
  app("almanac", "Almanac", calendar, "red", "reading"),
  app("aria", "Aria Tuner", guitar, "orange", "media"),
  app("astro", "Astrolabe", telescope, "indigo", "reading"),
  app("bento", "Bento", boxes, "red", "productivity"),
  app("brushwork", "Brushwork", brush, "pink", "creativity"),
  app("cartograph", "Cartograph", mapPin, "green", "reading"),
  app("cinema", "Cinema Night", clapperboard, "purple", "media"),
  app("commute", "Commute", trainFront, "blue", "reading"),
  app("dataport", "Dataport", database, "gray", "development"),
  app("drama", "Drama Club", drama, "purple", "games"),
  app("fieldnotes", "Field Notes", leaf, "green", "productivity"),
  app("fitness", "Fitness", dumbbell, "red", "utilities"),
  app("flight", "Flight Log", plane, "blue", "reading"),
  app("garden", "Garden Planner", sprout, "green", "productivity"),
  app("glyphs", "Glyphs", shapes, "orange", "creativity"),
  app("headroom", "Headroom", headphones, "indigo", "media"),
  app("heartbeat", "Heartbeat", heartPulse, "red", "utilities"),
  app("inboxzero", "Inbox Zero", inbox, "blue", "productivity"),
  app("labbench", "Lab Bench", flaskConical, "teal", "development"),
  app("layers", "Layers", layers, "purple", "creativity"),
  app("lexicon", "Lexicon", bookOpen, "orange", "reading"),
  app("lighthouse", "Lighthouse", sunMedium, "yellow", "utilities"),
  app("mainframe", "Mainframe", server, "gray", "development"),
  app("molecule", "Molecule", atom, "teal", "development"),
  app("mosaic", "Mosaic", puzzle, "orange", "games"),
  app("pantry", "Pantry", pizza, "red", "reading"),
  app("patchbay", "Patchbay", disc3, "gray", "media"),
  app("payday", "Payday", banknote, "green", "productivity"),
  app("pinboard", "Pinboard", stickyNote, "yellow", "productivity"),
  app("qrkit", "QR Kit", qrCode, "gray", "utilities"),
  app("receipts", "Receipts", receipt, "teal", "productivity"),
  app("rocketry", "Rocketry", rocket, "red", "games"),
  app("sampler", "Microscope Lab", microscope, "teal", "reading"),
  app("screens", "Screens", monitor, "blue", "utilities"),
  app("starfield", "Starfield", star, "yellow", "games"),
  app("summit", "Summit", mountain, "green", "games"),
  app("teamroom", "Teamroom", users, "indigo", "productivity"),
  app("thermo", "Thermostat", thermometer, "orange", "utilities"),
  app("ticketing", "Ticket Desk", ticket, "pink", "productivity"),
  app("toolbox", "Toolbox", wrench, "gray", "utilities"),
  app("transit", "Transit", bus, "blue", "reading"),
  app("treasury", "Treasury", landmark, "gray", "productivity"),
  app("trophies", "Trophy Case", trophy, "yellow", "games"),
  app("tutor", "Tutor", graduationCap, "indigo", "reading"),
  app("vitals", "Vitals", stethoscope, "red", "utilities"),
  app("wallet", "Wallet", wallet, "teal", "productivity"),
  app("watchlist", "Watchlist", tv, "purple", "media"),
  app("windows", "Window Tiler", appWindow, "gray", "utilities"),
  app("downloader", "Downloader", download, "blue", "utilities"),
  app("recorder", "Screen Recorder", video, "red", "utilities"),
];

const LONG_TAIL: readonly LauncherApp[] = PREFIXES.flatMap((p, i) => KINDS.filter((_, j) => (i + j) % 2 === 0).map(k =>
  app(`${p}-${k.word}`.toLowerCase(), `${p} ${k.word}`, k.icon, k.tint, k.category)));

const byName = (a: LauncherApp, b: LauncherApp) => a.name.localeCompare(b.name, "en");

/** The system's group in the grid, as GNOME's distributions ship one: the utilities a person
 *  seldom opens from the grid. Apps in it are not in the grid again. */
const UTILITY_IDS = new Set(["clock", "screenshot", "disks", "monitor", "printers", "fonts", "translate", "terminal", "passwords"]);

/** The grid: the system's apps first in their own order, then the rest alphabetically, with the
 *  Utilities group at the end (Launchpad's and GNOME's default arrangement before any user change). */
function gridOf(apps: readonly LauncherApp[]): GridItem[] {
  const system = SYSTEM.filter(a => apps.includes(a) && !UTILITY_IDS.has(a.id));
  const utilities = [...apps].filter(a => UTILITY_IDS.has(a.id)).sort(byName);
  // A new machine has too few to group: no folder below six.
  const grouped = utilities.length >= 6;
  const rest = apps.filter(a => !SYSTEM.includes(a) && !(grouped && UTILITY_IDS.has(a.id))).sort(byName);
  const ungroupedSystem = grouped ? [] : SYSTEM.filter(a => apps.includes(a) && UTILITY_IDS.has(a.id));
  return [
    ...system.map(a => ({ kind: "app" as const, app: a })),
    ...ungroupedSystem.map(a => ({ kind: "app" as const, app: a })),
    ...rest.map(a => ({ kind: "app" as const, app: a })),
    ...(grouped ? [{ kind: "folder" as const, folder: { id: "utilities", name: "Utilities", apps: utilities } }] : []),
  ];
}

const setOf = (id: AppSetId, label: string, apps: readonly LauncherApp[]): AppSet => ({ id, label, apps: [...apps].sort(byName), items: gridOf(apps) });

export const APP_SETS: Record<AppSetId, AppSet> = {
  new: setOf("new", "A new machine (12)", SYSTEM),
  everyday: setOf("everyday", `Everyday (${SYSTEM.length + EVERYDAY.length})`, [...SYSTEM, ...EVERYDAY]),
  loaded: setOf("loaded", `Loaded (${SYSTEM.length + EVERYDAY.length + SINGLES.length + LONG_TAIL.length})`, [...SYSTEM, ...EVERYDAY, ...SINGLES, ...LONG_TAIL]),
};

export const APP_SET_IDS: readonly AppSetId[] = ["new", "everyday", "loaded"];

export const CATEGORY_ORDER: readonly Category[] = ["system", "productivity", "creativity", "media", "reading", "games", "utilities", "development"];

//
// Functions.
//

/** The apps whose name has a word starting with `query` (case and accents ignored), in the
 *  set's alphabetical order, names that start with it first. An empty query is every app. */
export function filterApps(apps: readonly LauncherApp[], query: string): LauncherApp[] {
  const fold = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  const q = fold(query.trim());
  if (q === "") {
    return [...apps];
  }
  const starts = apps.filter(a => fold(a.name).startsWith(q));
  const inWord = apps.filter(a => !fold(a.name).startsWith(q) && fold(a.name).split(/[\s\-]+/).some(w => w.startsWith(q)));
  return [...starts, ...inWord];
}

/** The grid's cells for a query: the set's arrangement when empty, the matching apps when not
 *  (a group's apps are found too; groups themselves are not shown while filtering). */
export function itemsFor(set: AppSet, query: string): GridItem[] {
  return query.trim() === "" ? [...set.items] : filterApps(set.apps, query).map(a => ({ kind: "app" as const, app: a }));
}

/** The name an item is read by. */
export const itemName = (item: GridItem): string => (item.kind === "app" ? item.app.name : item.folder.name);

export const itemId = (item: GridItem): string => (item.kind === "app" ? item.app.id : `folder-${item.folder.id}`);
