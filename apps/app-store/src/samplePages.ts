// Made-up apps with what real catalogs hold of an app: one with much, one with almost nothing, one with
// long names, and one that the person has and that has an update. For the canvas only (T3124).
import { sampleIcon } from "./sampleIcon.ts";
import { sampleDrawnIcon } from "./sampleDrawnIcon.ts";
import { sampleMarket } from "./sampleMarket.ts";
import { NOTE_PICTURES, PAPER_PICTURES, STAR_PICTURES } from "./samplePictures.ts";
import type { AppDetails } from "./appDetails.ts";
import type { Examples, Listing } from "./useMarket.ts";

export const MUCH = "org.example.StarAtlas";
export const LITTLE = "org.example.Spanner";
export const LONG = "org.example.ManuscriptWorkbench";
export const UPDATED = "org.example.Margin";

const FLATPORT = "Flatport";
const FLATHUB = "Flathub";
const WINDOW = ["sockets=wayland;", "devices=dri;"];

const STAR_ATLAS: AppDetails = {
  source: FLATPORT,
  pictures: STAR_PICTURES,
  languages: 14,
  testedOn: "2026-12-18",
  uses: {
    asks: ["files", "location", "notifications"],
    folders: [{ name: "xdg-pictures", level: "write" }],
    has: ["network", "sound"],
    requests: ["shared=network;", "sockets=pulseaudio;", ...WINDOW, "filesystems=xdg-pictures;",
      "[System Bus Policy] org.freedesktop.GeoClue2=talk", "[Session Bus Policy] org.freedesktop.Notifications=talk"],
  },
  releases: [
    { version: "3.2", date: "2026-12-14", notes: `- The Quadrantids, with the hours in which most of them fall
- Turn the map with two fingers, and it keeps the horizon level
- Saturn’s rings are drawn at the tilt they have tonight
- An observing list can be printed on one page
- Searching for a star by its catalog number finds it again
- The map no longer goes dark after the computer wakes up` },
    { version: "3.1.2", date: "2026-11-20", notes: "- Times are right again in places that don’t change their clocks\n- The small window remembers its zoom" },
    { version: "3.1", date: "2026-10-28", notes: "- Moons of Jupiter and Saturn, with their names\n- A red screen that keeps your eyes used to the dark\n- Faster on computers without a graphics card of their own" },
    { version: "3.0", date: "2026-08-03", notes: "- A new map with 1.7 million stars\n- Lists of what you’ve seen, with your own notes" },
  ],
};

const DESCRIPTION = `Point to any part of the sky and see what is there. Star Atlas shows the stars, planets and constellations over the place where you are, at any hour of any night.

Start with tonight: a short list says what is worth going out for, when it rises, and whether you need binoculars. Then follow a planet across the sky, or jump ahead to the next eclipse and watch it happen from your own street.

With Star Atlas you can:
- Find 1.7 million stars, all planets and their larger moons
- See the constellations of 24 cultures, with the stories behind them
- Keep a list for the next clear night, and note down what you saw
- Print a map for a walk without a screen
- Dim everything to red, so that your eyes stay used to the dark

The whole map is on your computer, so it works in a field without a network. A network is only needed for the weather and for new comets.

Star Atlas is made by two people who would rather be outside. It has no ads and no accounts.`;

const spanner = (): Listing => ({
  id: LITTLE, name: "Spanner", summary: "Convert between metric and imperial thread sizes", category: 7,
  icon: sampleDrawnIcon("ruler"), version: "0.4", size: 2, requests: WINDOW,
});

const workbench = (): Listing => ({
  id: LONG, name: "Collaborative Manuscript and Bibliography Workbench",
  publisher: "International Association for Open Scholarly Publishing and Documentation",
  summary: "Collect sources, write with co-authors and prepare a manuscript for any of 2,300 journals",
  description: "Keep every source of a manuscript in one table, cite it while you write, and let the workbench set the bibliography in the style that the journal asks for.\n\nCo-authors see each other’s changes as they are made. Nothing leaves your computer until you invite the first one.",
  category: 4, icon: sampleDrawnIcon("pages"), version: "2026.12.1", size: 1843, license: "AGPL-3.0-or-later",
  details: {
    pictures: PAPER_PICTURES, languages: 41,
    uses: {
      asks: ["files", "notifications"],
      folders: [{ name: "xdg-documents", level: "write" }, { name: "xdg-download", level: "read" }],
      has: ["network"],
      requests: ["shared=network;", ...WINDOW, "filesystems=xdg-documents;", "filesystems=xdg-download:ro;", "[Session Bus Policy] org.freedesktop.Notifications=talk"],
    },
    releases: [{ version: "2026.12.1", date: "2026-12-09", notes: "- Citation styles of 40 more journals\n- A table of sources with more than 10,000 rows opens at once" }],
  },
});

const MARGIN: Partial<Listing> = {
  version: "5.1", size: 86, license: "MIT",
  description: `Write down a thought before it’s gone, or work on a longer piece for weeks. Margin keeps both in one list and never asks where to save.

Outlines fold away what you aren’t working on. Tags bring together what belongs together. Everything is stored on this computer as plain text.`,
  details: {
    source: FLATPORT, pictures: NOTE_PICTURES, languages: 23, testedOn: "2026-12-29",
    uses: { asks: ["files"], folders: [{ name: "xdg-documents", level: "write" }], has: [], requests: [...WINDOW, "filesystems=xdg-documents;"] },
    releases: [
      { version: "5.1", date: "2026-12-28", notes: "- Check off an item with Command and Return\n- A note opens where you left it, also after a restart\n- Long notes scroll smoothly again" },
      { version: "5.0", date: "2026-11-11", notes: "- Outlines, with parts that fold away\n- Tags in the sidebar" },
    ],
  },
};

const more = (): Readonly<Record<string, Partial<Listing>>> => ({
  [MUCH]: { description: DESCRIPTION, details: STAR_ATLAS, icon: sampleDrawnIcon("star"), version: "3.2", size: 412, license: "GPL-3.0-or-later" },
  "org.example.FieldNotes": { icon: sampleDrawnIcon("leaf"), details: { source: FLATPORT } },
  [UPDATED]: { ...MARGIN, icon: sampleIcon(5) },
});

/** The sample catalog with these apps in it. `failsOnce`: the first install of any app fails. */
export function samplePages(failsOnce = false): Examples {
  const market = sampleMarket();
  const known = more();
  const filled = (app: Listing): Listing => {
    const listing = { ...app, ...known[app.id] };
    return { ...listing, details: { source: FLATHUB, ...listing.details } };
  };
  const items = [...market.items, workbench(), spanner()].map(filled);
  const byId = new Map(items.map(app => [app.id, app]));
  const now = (app: Listing) => byId.get(app.id)!;
  return {
    ...market,
    items,
    hasPages: true,
    failsOnce,
    picks: market.picks.map(now),
    chart: market.chart.map(now),
    categories: market.categories.map(shelf => ({ picks: shelf.picks.map(now), chart: shelf.chart.map(now) })),
    recent: market.recent.filter(update => update.app.id !== UPDATED).map(update => ({ ...update, app: now(update.app) })),
    initial: { ...market.initial, "org.example.Paperplane": "installed", [UPDATED]: "new" },
  };
}
