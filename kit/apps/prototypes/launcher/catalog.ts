// The quick launcher's made-up world (T143): about 40 installed apps and a few hundred files, the
// same every time, so that pictures and checks repeat. Each result is one object made here once:
// a search returns these objects, never copies, so the results list can tell by identity which
// rows did not change from one keystroke to the next (docs/lists.md, "A change of data").
import type { Icon as IconData } from "@rouge-kit/icons";
import {
  appWindow, book, bookOpen, bot, calculator, calendar, camera, chartLine, clipboard, clock, cloud, code, fileArchive, fileCode,
  fileImage, fileMusic, fileSpreadsheet, fileText, fileVideoCamera, folder, gamepad2, globe, image, keyboard, layoutGrid, lock,
  mail, mapPin, messageCircle, mic, music, notebookPen, palette, penTool, presentation, settings, sheet, terminal, thermometer,
  video, volume2, wifi,
} from "@rouge-kit/icons";

//
// Types.
//

/** A tile's color: the dock's two and six more. */
export type Hue = "blue" | "green" | "red" | "orange" | "violet" | "teal" | "gray" | "pink";

export const HUES: readonly Hue[] = ["blue", "green", "red", "orange", "violet", "teal", "gray", "pink"];

export type ResultKind = "app" | "file" | "folder" | "calculation" | "conversion" | "more";

/** One row of results: what it shows and what opening it does. */
export interface ResultItem {
  readonly id: string;
  readonly kind: ResultKind;
  readonly title: string;
  /** Secondary text: an app's kind, a file's folder, a calculation's expression. */
  readonly detail: string;
  readonly icon: IconData;
  /** An app's tile color; undefined for a file, drawn as a bare glyph. */
  readonly hue: Hue | undefined;
}

export interface LauncherApp extends ResultItem {
  readonly kind: "app";
  /** Other words that find it ("browser" finds Web). */
  readonly keywords: readonly string[];
  /** How often it was opened: the tie-break between equal matches. */
  readonly launches: number;
}

export interface LauncherFile extends ResultItem {
  readonly kind: "file" | "folder";
  /** Days since it was changed: the tie-break between equal matches. */
  readonly age: number;
  readonly size: string;
}

//
// Constants.
//

const app = (name: string, icon: IconData, hue: Hue, launches: number, keywords: string[] = []): LauncherApp => ({
  id: `app-${name.toLowerCase().replace(/[^a-z0-9]+/g, "-")}`, kind: "app", title: name, detail: "Application", icon, hue, keywords, launches,
});

export const APPS: readonly LauncherApp[] = [
  app("Files", folder, "blue", 940, ["finder", "explorer", "folders"]),
  app("Messages", messageCircle, "green", 880, ["chat", "sms"]),
  app("Web", globe, "blue", 990, ["browser", "internet", "safari", "firefox"]),
  app("Mail", mail, "blue", 610, ["email", "inbox"]),
  app("Calendar", calendar, "red", 420, ["events", "schedule"]),
  app("Calculator", calculator, "gray", 130, ["math"]),
  app("Camera", camera, "gray", 40, ["photo", "webcam"]),
  app("Clock", clock, "orange", 55, ["alarm", "timer", "stopwatch"]),
  app("Contacts", bookOpen, "orange", 70, ["people", "address book"]),
  app("Notes", notebookPen, "orange", 520, ["memo"]),
  app("Photos", image, "pink", 260, ["pictures", "gallery"]),
  app("Music", music, "red", 300, ["songs", "player"]),
  app("Videos", video, "violet", 90, ["movies", "player"]),
  app("Podcasts", mic, "violet", 35, []),
  app("Books", book, "orange", 25, ["reader", "ebook"]),
  app("Maps", mapPin, "green", 75, ["directions", "location"]),
  app("Weather", cloud, "teal", 160, ["forecast"]),
  app("Terminal", terminal, "gray", 720, ["console", "shell", "command line"]),
  app("Code", code, "blue", 650, ["editor", "ide", "development"]),
  app("Agents", bot, "violet", 800, ["assistant", "ai"]),
  app("Settings", settings, "gray", 210, ["preferences", "system", "control panel"]),
  app("Spreadsheets", sheet, "green", 140, ["excel", "numbers", "tables"]),
  app("Slides", presentation, "orange", 60, ["keynote", "powerpoint", "presentation"]),
  app("Documents", fileText, "blue", 230, ["word", "pages", "writer"]),
  app("Draw", penTool, "pink", 45, ["illustration", "vector"]),
  app("Paint", palette, "pink", 30, ["image editor"]),
  app("Screenshot", appWindow, "gray", 110, ["capture", "screen"]),
  app("Clipboard", clipboard, "gray", 20, ["paste", "history"]),
  app("Activity", chartLine, "green", 65, ["task manager", "processes", "monitor"]),
  app("Archive", fileArchive, "gray", 15, ["zip", "unzip", "compress"]),
  app("Passwords", lock, "gray", 85, ["keychain", "secrets"]),
  app("Sound", volume2, "gray", 30, ["audio", "volume"]),
  app("Network", wifi, "blue", 25, ["wi-fi", "internet"]),
  app("Keyboard", keyboard, "gray", 10, ["input", "layout"]),
  app("Thermals", thermometer, "red", 5, ["temperature", "fans"]),
  app("Games", gamepad2, "violet", 50, ["play"]),
  app("App Store", layoutGrid, "blue", 95, ["software", "install"]),
  app("Recorder", mic, "red", 18, ["voice memos", "audio"]),
  app("Scanner", fileImage, "teal", 8, ["scan", "document"]),
  app("Remote Desktop Connection Manager for Teams and Classrooms", appWindow, "teal", 3, ["vnc", "rdp"]),
];

/** The apps opened last, newest first: what the empty field may show. */
export const RECENT_APPS: readonly LauncherApp[] = ["Messages", "Web", "Code", "Agents", "Files", "Notes"]
  .map((n) => APPS.find((a) => a.title === n)!);

// The files: names made from a seeded sequence of stems, in a handful of folders.
const FOLDERS = ["Documents", "Documents/Projects", "Documents/Taxes", "Desktop", "Downloads", "Pictures/Trips", "Music/Mixes", "Code/rouge-notes", "Movies", "Documents/Recipes"];

const STEMS = [
  "Budget", "Report", "Resume", "Receipt", "Recipe", "Release notes", "Research", "Reading list", "Roadmap", "Review",
  "Invoice", "Itinerary", "Interview", "Meeting notes", "Minutes", "Mockup", "Proposal", "Presentation", "Project plan", "Photo",
  "Screenshot", "Scan", "Schedule", "Statement", "Summary", "Contract", "Calendar export", "Checklist", "Draft", "Design review",
  "Lease", "Letter", "Logo", "Manual", "Map", "Notes", "Packing list", "Playlist", "Podcast episode", "Quarterly results",
];

const TYPES: readonly { readonly ext: string; readonly icon: IconData; readonly kind: string }[] = [
  { ext: "pdf", icon: fileText, kind: "PDF document" },
  { ext: "md", icon: fileText, kind: "Text" },
  { ext: "ods", icon: fileSpreadsheet, kind: "Spreadsheet" },
  { ext: "png", icon: fileImage, kind: "Image" },
  { ext: "mp3", icon: fileMusic, kind: "Audio" },
  { ext: "mp4", icon: fileVideoCamera, kind: "Movie" },
  { ext: "ts", icon: fileCode, kind: "Source code" },
  { ext: "zip", icon: fileArchive, kind: "Archive" },
];

// A small seeded sequence (as the Files fixture's), so the files are the same every time.
const next = (() => {
  let s = 7;
  return () => {
    s = (s * 1103515245 + 12345) % 2147483648;
    return s / 2147483648;
  };
})();

const pick = <T>(xs: readonly T[]): T => xs[Math.floor(next() * xs.length)]!;

const YEARS = ["2024", "2025", "2026"];
const MONTHS = ["January", "March", "May", "June", "September", "November"];

const made: LauncherFile[] = Array.from({ length: 320 }, (_, i) => {
  const stem = STEMS[i % STEMS.length]!;
  const type = pick(TYPES);
  const tail = next() < 0.5 ? ` ${pick(MONTHS)} ${pick(YEARS)}` : ` ${pick(YEARS)}`;
  const name = `${stem}${tail}${i >= STEMS.length * 4 ? ` (${Math.floor(i / STEMS.length)})` : ""}.${type.ext}`;
  const where = pick(FOLDERS);
  const age = Math.floor(next() * 400);
  const kb = Math.floor(next() * 9000) + 12;
  return {
    id: `file-${i}`, kind: "file", title: name, detail: `~/${where}`, icon: type.icon, hue: undefined, age,
    size: kb > 1000 ? `${(kb / 1000).toFixed(1)} MB` : `${kb} KB`,
  };
});

const folders: LauncherFile[] = FOLDERS.map((f, i) => ({
  id: `folder-${i}`, kind: "folder", title: f.split("/").pop()!, detail: `~/${f.split("/").slice(0, -1).join("/")}`.replace(/\/$/, ""),
  icon: folder, hue: undefined, age: i * 3, size: "",
}));

/** A file with a very long name, for the case that shows truncation. */
const LONG: LauncherFile = {
  id: "file-long", kind: "file", icon: fileText, hue: undefined, age: 2, size: "48 KB", detail: "~/Documents/Projects",
  title: "Quarterly planning notes for the infrastructure migration working group, final draft seven (reviewed by everyone).md",
};

export const FILES: readonly LauncherFile[] = [...folders, LONG, ...made];

/** Every searchable name, by id: the opened row is named from here in the canvas. */
export const BY_ID: ReadonlyMap<string, ResultItem> = new Map<string, ResultItem>([...APPS, ...FILES].map((r) => [r.id, r]));
