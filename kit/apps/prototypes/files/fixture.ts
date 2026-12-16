// The Files prototype's disk: a fixture SQLite database of a few hundred files in nested folders
// (a home folder, applications, a backup drive) and one folder of 10,000 photos. Everything is
// made up and generated the same way every time (a seeded sequence), so pictures and tests are
// repeatable. No JSX here: it runs under plain Node for the unit tests.

/** The time the entry sees (`now`): the dates in the fixture are set around it. */
export const NOW = "2026-01-15T16:40:00Z";
const NOW_S = Date.parse(NOW) / 1000;

/** Folders the sidebar names, by id. */
export const PLACES = {
  disk: 1,
  applications: 2,
  library: 3,
  system: 4,
  users: 5,
  shared: 6,
  home: 7,
  backup: 8,
  desktop: 10,
  documents: 11,
  downloads: 12,
  music: 13,
  pictures: 14,
  movies: 15,
  public: 16,
} as const;

/** An empty folder (Public, then Drop Box). */
export const DROP_BOX = 17;

/** The folder of 10,000 photos (Pictures, then Camera Roll). */
export const CAMERA_ROLL = 20;
export const CAMERA_ROLL_COUNT = 10_000;

export interface FileRow {
  id: number;
  parent: number | null;
  name: string;
  kind: string;
  /** Bytes; null for a folder. */
  size: number | null;
  /** Seconds since 1970 (UTC). */
  modified: number;
  folder: 0 | 1;
}

// A seeded sequence (a linear congruential generator), so the fixture is the same every time.
function sequence(seed: number) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

const KINDS: Record<string, string> = {
  pdf: "PDF Document",
  txt: "Plain Text",
  md: "Markdown Document",
  odt: "Text Document",
  ods: "Spreadsheet",
  odp: "Presentation",
  csv: "CSV Document",
  png: "PNG Image",
  jpg: "JPEG Image",
  svg: "SVG Image",
  flac: "FLAC Audio",
  mp3: "MP3 Audio",
  mp4: "MPEG-4 Movie",
  zip: "ZIP Archive",
  json: "JSON Document",
  html: "HTML Document",
  css: "CSS Style Sheet",
  ts: "TypeScript Source",
  ttf: "TrueType Font",
  log: "Log File",
  img: "Disk Image",
  app: "Application",
};

/** The kind Finder would show for a name: from its extension. */
export function kindOf(name: string): string {
  const ext = name.includes(".") ? name.slice(name.lastIndexOf(".") + 1).toLowerCase() : "";
  return KINDS[ext] ?? "Document";
}

export function buildFixture(): { sql: string; rows: FileRow[] } {
  const rnd = sequence(20260115);
  const rows: FileRow[] = [];
  let next = 100;
  // A time in the last `days` days, more often recent.
  const ago = (days: number) => Math.round(NOW_S - rnd() * rnd() * days * 86400 - 60);
  const size = (min: number, max: number) => Math.round(min + rnd() * (max - min));
  const folder = (name: string, parent: number | null, id = next++, days = 200): number => {
    rows.push({ id, parent, name, kind: "Folder", size: null, modified: ago(days), folder: 1 });
    return id;
  };
  const file = (name: string, parent: number, bytes: number, days = 200) => {
    rows.push({ id: next++, parent, name, kind: kindOf(name), size: bytes, modified: ago(days), folder: 0 });
  };

  // The disk.
  folder("System Disk", null, PLACES.disk, 900);
  folder("Applications", PLACES.disk, PLACES.applications, 60);
  folder("Library", PLACES.disk, PLACES.library, 300);
  folder("System", PLACES.disk, PLACES.system, 400);
  folder("Users", PLACES.disk, PLACES.users, 400);
  folder("Shared", PLACES.users, PLACES.shared, 400);
  folder("sam", PLACES.users, PLACES.home, 30);
  folder("Backup Drive", null, PLACES.backup, 20);
  for (const [name, id] of [["Desktop", PLACES.desktop], ["Documents", PLACES.documents], ["Downloads", PLACES.downloads],
    ["Music", PLACES.music], ["Pictures", PLACES.pictures], ["Movies", PLACES.movies], ["Public", PLACES.public]] as const) {
    folder(name, PLACES.home, id, 10);
  }

  const APPS = ["Books", "Calculator", "Calendar", "Camera", "Chess", "Clock", "Code Editor", "Contacts", "Disk Utility", "Files",
    "Fonts", "Image Viewer", "Maps", "Messages", "Music", "Notes", "Photos", "Podcasts", "Reminders", "Screenshot", "Settings",
    "System Monitor", "Terminal", "Text Editor", "Video Player", "Voice Memos", "Weather", "Web Browser"];
  for (const a of APPS) file(`${a}.app`, PLACES.applications, size(4e6, 420e6), 90);

  for (const f of ["Caches", "Fonts", "Logs", "Preferences"]) {
    const id = folder(f, PLACES.library, next++, 120);
    for (let i = 1; i <= 6; i++) {
      const name = f === "Fonts" ? `Inter ${["Regular", "Medium", "Semibold", "Bold", "Italic", "Light"][i - 1]}.ttf`
        : f === "Logs" ? `system-${String(i).padStart(2, "0")}.log` : f === "Caches" ? `cache-${i}.img` : `settings-${i}.json`;
      file(name, id, size(2e3, 9e6), 120);
    }
  }
  for (const f of ["Boot", "Firmware"]) {
    const id = folder(f, PLACES.system, next++, 400);
    for (let i = 1; i <= 4; i++) file(`${f.toLowerCase()}-${i}.img`, id, size(2e6, 80e6), 400);
  }
  file("Read Me.txt", PLACES.shared, 1820, 300);
  file("Printer Setup.pdf", PLACES.shared, 412_000, 300);

  file("Boarding Pass.pdf", PLACES.desktop, 184_300, 3);
  file("Notes.txt", PLACES.desktop, 3_412, 1);
  file("Screenshot 2026-01-14 at 10.12.03.png", PLACES.desktop, 1_204_000, 2);
  file("Screenshot 2026-01-15 at 09.41.27.png", PLACES.desktop, 988_000, 0.2);
  file("Floor Plan.svg", PLACES.desktop, 64_000, 6);
  file("Packing List.md", PLACES.desktop, 2_100, 4);
  file("Invoice 2026-001.pdf", PLACES.desktop, 92_000, 5);

  // Documents: projects, taxes, recipes, letters, and loose files.
  const projects = folder("Projects", PLACES.documents, next++, 20);
  const shed = folder("Garden Shed", projects, next++, 40);
  for (const n of ["Budget.ods", "Materials.csv", "Plan.pdf", "Front.png", "Side.png", "Permit Application.pdf", "Notes.md", "Timeline.ods"]) file(n, shed, size(4e3, 3e6), 60);
  const kitchen = folder("Kitchen Remodel", projects, next++, 15);
  for (let i = 1; i <= 12; i++) file(i <= 6 ? `Quote ${i}.pdf` : `Photo ${i - 6}.jpg`, kitchen, size(80e3, 4e6), 30);
  const web = folder("Website", projects, next++, 8);
  const assets = folder("assets", web, next++, 8);
  for (let i = 1; i <= 15; i++) file(i <= 10 ? `photo-${String(i).padStart(2, "0")}.jpg` : `icon-${i - 10}.svg`, assets, size(3e3, 2e6), 20);
  for (const n of ["index.html", "about.html", "contact.html", "style.css", "main.ts", "README.md", "site.json", "robots.txt", "favicon.svg", "sitemap.json"]) file(n, web, size(400, 40e3), 10);
  const taxes = folder("Taxes", PLACES.documents, next++, 90);
  for (const y of [2023, 2024, 2025]) {
    const id = folder(String(y), taxes, next++, 90);
    for (const n of ["Return.pdf", "Receipts.zip", "Statement Q1.pdf", "Statement Q2.pdf", "Statement Q3.pdf", "Statement Q4.pdf"]) file(`${y} ${n}`, id, size(40e3, 8e6), 300);
  }
  const recipes = folder("Recipes", PLACES.documents, next++, 50);
  for (const n of ["Apple Pie", "Banana Bread", "Bean Chili", "Carrot Soup", "Cheese Scones", "Chicken Curry", "Fish Tacos", "Focaccia",
    "Granola", "Lemon Tart", "Lentil Stew", "Mushroom Risotto", "Pancakes", "Pumpkin Bread", "Ratatouille", "Shortbread", "Tomato Sauce", "Waffles"]) file(`${n}.md`, recipes, size(900, 6e3), 200);
  const letters = folder("Letters", PLACES.documents, next++, 70);
  for (let i = 1; i <= 9; i++) file(`Letter ${String(i).padStart(2, "0")}.odt`, letters, size(12e3, 90e3), 300);
  for (const n of ["Annual Report.odt", "Budget 2026.ods", "Car Insurance.pdf", "Lease.pdf", "Meeting Notes.md", "Packing List.odt",
    "Passport Scan.pdf", "Presentation.odp", "Reading List.md", "Resume.odt", "Savings.ods", "Warranty.pdf", "Wedding Speech.odt",
    "Book Club.md", "Garden Plan.png", "Gym Schedule.pdf", "House Inventory.ods", "Insurance Claim.pdf", "Medical Records.zip",
    "Phone Numbers.csv", "Quarterly Review.odp", "Thank You Notes.odt", "Travel Itinerary.pdf", "Vaccination Card.pdf"]) {
    file(n, PLACES.documents, size(2e3, 6e6), 120);
  }

  // Downloads: a mixed heap.
  const DL = ["installer.img", "manual.pdf", "photo.jpg", "podcast.mp3", "statement.pdf", "slides.odp", "data.csv", "archive.zip", "song.flac", "clip.mp4"];
  for (let i = 0; i < 45; i++) {
    const base = DL[i % DL.length]!;
    const dot = base.lastIndexOf(".");
    file(i < DL.length ? base : `${base.slice(0, dot)} (${Math.floor(i / DL.length)})${base.slice(dot)}`, PLACES.downloads, size(20e3, 800e6), 40);
  }

  // Music: albums of ten tracks.
  const ALBUMS = ["Harbor Lights", "Night Train", "Paper Kites", "Quiet Hours", "Summer Static", "Winter Garden"];
  const TRACKS = ["Opening", "Low Tide", "Northbound", "Glass", "Afterglow", "Lanterns", "Undertow", "Small Hours", "Driftwood", "Closing"];
  for (const a of ALBUMS) {
    const id = folder(a, PLACES.music, next++, 500);
    TRACKS.forEach((t, i) => file(`${String(i + 1).padStart(2, "0")} ${t}.flac`, id, size(18e6, 60e6), 500));
  }

  // Pictures: the camera roll (generated in SQL below), screenshots, wallpapers.
  folder("Camera Roll", PLACES.pictures, CAMERA_ROLL, 1);
  const shots = folder("Screenshots", PLACES.pictures, next++, 2);
  for (let i = 1; i <= 40; i++) file(`Screenshot ${String(i).padStart(3, "0")}.png`, shots, size(200e3, 3e6), 90);
  const walls = folder("Wallpapers", PLACES.pictures, next++, 200);
  for (const n of ["Aurora", "Canyon", "Coast", "Desert", "Dunes", "Fjord", "Forest", "Glacier", "Lagoon", "Meadow", "Mesa", "Prairie", "Reef", "Tundra"]) file(`${n}.jpg`, walls, size(2e6, 12e6), 400);
  for (const n of ["Birthday.jpg", "Concert.jpg", "Hike.jpg", "Market.jpg", "Picnic.jpg", "Snow Day.jpg"]) file(n, PLACES.pictures, size(1e6, 6e6), 200);

  for (const n of ["Holiday 2025.mp4", "Recital.mp4", "Garden Timelapse.mp4", "Interview.mp4", "First Steps.mp4"]) file(n, PLACES.movies, size(60e6, 2e9), 300);
  folder("Drop Box", PLACES.public, DROP_BOX, 400);

  // The backup drive: a folder per backup.
  const backups = folder("Backups", PLACES.backup, next++, 3);
  for (let i = 0; i < 12; i++) {
    const day = new Date((NOW_S - (i * 7 + 2) * 86400) * 1000).toISOString().slice(0, 10);
    const id = folder(day, backups, next++, 2);
    for (const n of ["Documents.zip", "Pictures.zip", "Settings.zip"]) file(n, id, size(80e6, 4e9), 2);
  }
  file("Backup Log.txt", PLACES.backup, 48_000, 2);

  const q = (v: unknown) => (v === null ? "NULL" : typeof v === "number" ? String(v) : `'${String(v).replace(/'/g, "''")}'`);
  const values = rows.map((r) => `(${[r.id, r.parent, r.name, r.kind, r.size, r.modified, r.folder].map(q).join(",")})`).join(",\n");
  // The camera roll: IMG_0001.jpg to IMG_10000.jpg, a photo every 40 minutes or so back from
  // yesterday, sizes spread between 1.2 and 7 MB.
  const sql = `
CREATE TABLE files (
  id INTEGER PRIMARY KEY,
  parent INTEGER,
  name TEXT NOT NULL,
  kind TEXT NOT NULL,
  size INTEGER,
  modified INTEGER NOT NULL,
  folder INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX files_parent ON files (parent);
INSERT INTO files (id, parent, name, kind, size, modified, folder) VALUES
${values};
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ${CAMERA_ROLL_COUNT})
INSERT INTO files (id, parent, name, kind, size, modified, folder)
SELECT 100000 + i, ${CAMERA_ROLL}, printf('IMG_%04d.jpg', i), 'JPEG Image', 1200000 + (i * 7919) % 5800000,
  ${NOW_S - 86400} - (${CAMERA_ROLL_COUNT} - i) * 2400 - (i * 37) % 900, 0 FROM n;
`;
  return { sql, rows };
}

/** The fixture as SQL, made once. */
export const FIXTURE = buildFixture().sql;
