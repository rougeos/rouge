// Made-up pages and profiles: a small journal about a coast, on a reserved address.
import {
  anchor, bookOpen, briefcase, camera, clock, cloudSun, compass, feather, hammer, house, map, sailboat, ship, utensils, waves,
} from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { Page, Profile, SavedPage, Tab } from "./types.ts";

//
// Sample pages.
//

const islands: Page = {
  title: t.string`The outer islands`, section: t.string`Journal`, address: "northlight.example/islands",
  icon: sailboat, scene: "dawn",
  introduction: t.string`At first light, a single sail slips past the pines. We follow the old mail route to three quiet islands on the edge of the sound.`,
};
const passage: Page = {
  title: t.string`A winter crossing`, section: t.string`Passages`, address: "northlight.example/crossing",
  icon: compass, scene: "dusk",
  introduction: t.string`The last ferry leaves before dusk. On the upper deck, the crew count the lights on the distant shore, one by one.`,
};
const walks: Page = {
  title: t.string`Harbour walks`, section: t.string`Routes`, address: "northlight.example/routes",
  icon: map, scene: "fog",
  introduction: t.string`From the ferry steps, take the lane behind the boat sheds. A path through the pines brings you to the western headland in an hour.`,
};
const weather: Page = {
  title: t.string`Reading the fog`, section: t.string`Weather`, address: "northlight.example/weather",
  icon: cloudSun, scene: "fog",
  introduction: t.string`The islanders know when a bank of mist is coming in. Listen for the first low note of the buoy beyond the breakwater.`,
};
const photos: Page = {
  title: t.string`Last light`, section: t.string`Photos`, address: "northlight.example/light",
  icon: camera, scene: "dusk",
  introduction: t.string`One small camera, a roll of film and the hour before sundown. A photographer returns to the same point on the shore each evening.`,
};
const letters: Page = {
  title: t.string`Letters from sea`, section: t.string`Letters`, address: "northlight.example/letters",
  icon: feather, scene: "dawn",
  introduction: t.string`A notebook found in the chart room traces a summer of early starts, fresh bread from the quay and long days under sail.`,
};
const logbook: Page = {
  title: t.string`The logbook`, section: t.string`Archive`, address: "northlight.example/logbook",
  icon: bookOpen, scene: "dusk",
  introduction: t.string`On the longest day of the year the harbour never quite goes dark. A collection of short dispatches from our first season afloat.`,
};
const ferry: Page = {
  title: t.string`Ferry times`, section: t.string`Ferry`, address: "northlight.example/ferry",
  icon: ship, scene: "fog",
  introduction: t.string`Four sailings a day until the equinox. The early boat calls at the north quay first, and waits there for the post.`,
};
const tides: Page = {
  title: t.string`This week’s tides`, section: t.string`Tides`, address: "northlight.example/tides",
  icon: waves, scene: "dawn",
  introduction: t.string`High water comes a little later each day. Cross the causeway to the lighthouse well before noon on Thursday.`,
};
const workshop: Page = {
  title: t.string`In the boat shed`, section: t.string`Workshop`, address: "northlight.example/shed",
  icon: hammer, scene: "dusk",
  introduction: t.string`A clinker hull takes a winter to build. We spend a morning with the planks, the steam box and a great many copper nails.`,
};
const kitchen: Page = {
  title: t.string`Bread on the quay`, section: t.string`Kitchen`, address: "northlight.example/bread",
  icon: utensils, scene: "dawn",
  introduction: t.string`The baker lights the oven at three. By the time the first boat is in, there are rye loaves cooling on the sill.`,
};
const charts: Page = {
  title: t.string`Old charts`, section: t.string`Charts`, address: "northlight.example/charts",
  icon: anchor, scene: "fog",
  introduction: t.string`Soundings in fathoms, pencilled bearings and a coffee ring over the skerries. What a chart of 1911 still gets right.`,
};
const evenings: Page = {
  title: t.string`Long evenings`, section: t.string`Notes`, address: "northlight.example/evenings",
  icon: clock, scene: "dusk",
  introduction: t.string`Supper on the slipway while the light holds. Nobody looks at the time until the lamps come on across the water.`,
};

const headland: Page = {
  title: t.string`The western headland`, section: t.string`Headland`, address: "northlight.example/headland",
  icon: map, scene: "dawn",
  introduction: t.string`The path ends at a cairn above the skerries. On a clear morning you can count nine islands from it, and the smoke of the early boat.`,
};
const knots: Page = {
  title: t.string`Knots for a wet day`, section: t.string`Ropework`, address: "northlight.example/knots",
  icon: anchor, scene: "fog",
  introduction: t.string`A bowline, a sheet bend and a rolling hitch. Practise them by the stove until your hands no longer ask you which way round.`,
};
const seals: Page = {
  title: t.string`Seals off the skerry`, section: t.string`Wildlife`, address: "northlight.example/seals",
  icon: waves, scene: "dusk",
  introduction: t.string`They haul out on the flat rocks at half tide. Keep the engine low, stay downwind and they will hardly lift their heads.`,
};

export const PAGES: readonly Page[] = [
  islands, passage, walks, weather, photos, letters, logbook, ferry, tides, workshop, kitchen, charts, evenings, headland, knots, seals,
];

//
// Sample profiles.
//

const pin = (id: string, page: Page): SavedPage => ({ id, name: page.section, page });
const saved = (id: string, page: Page): SavedPage => ({ id, name: page.title, page });
const tab = (id: string, pages: readonly Page[], owner?: string): Tab => ({ id, history: pages, index: pages.length - 1, owner });

export const PROFILES: readonly Profile[] = [
  {
    id: "personal", name: t.string`Personal`, icon: house,
    pinned: [pin("journal", islands), pin("ferry", ferry), pin("tides", tides), pin("weather", weather), pin("letters", letters)],
    bookmarks: [
      {
        id: "trip", name: t.string`Summer trip`,
        children: [saved("walks", walks), saved("charts", charts), saved("bread", kitchen)],
      },
      { id: "reading", name: t.string`Reading`, children: [saved("crossing", passage), saved("logbook", logbook)] },
      { id: "boats", name: t.string`Boats`, children: [saved("shed", workshop)] },
      saved("light", photos),
    ],
    expanded: ["trip"],
    tabs: [
      tab("journal-tab", [islands, passage], "journal"),
      tab("walks-tab", [walks, headland], "walks"),
      tab("evenings", [evenings]),
      tab("knots", [knots]),
      tab("seals", [seals]),
    ],
    current: "journal-tab",
    closed: [],
  },
  {
    id: "studio", name: t.string`Studio`, icon: briefcase,
    pinned: [pin("s-photos", photos), pin("s-shed", workshop), pin("s-logbook", logbook), pin("s-bread", kitchen)],
    bookmarks: [
      { id: "commissions", name: t.string`Commissions`, children: [saved("s-crossing", passage), saved("s-letters", letters)] },
      { id: "reference", name: t.string`Reference`, children: [saved("s-charts", charts), saved("s-tides", tides)] },
    ],
    expanded: ["commissions"],
    tabs: [tab("s-photos-tab", [photos], "s-photos"), tab("s-draft", [evenings]), tab("s-notes", [knots])],
    current: "s-photos-tab",
    closed: [],
  },
];

//
// Many tabs.
//

const MORE: readonly string[] = [
  t.string`North quay moorings`, t.string`Splicing three strands`, t.string`The lighthouse keeper`, t.string`Sail repairs`,
  t.string`Terns on the point`, t.string`Lamp oil and wicks`, t.string`A short history of the pier`, t.string`Rope walk`,
  t.string`Smokehouse hours`, t.string`Winter storage`, t.string`Swimming places`, t.string`The causeway`,
  t.string`Birds of the sound`, t.string`Island school`, t.string`Post boat diary`, t.string`Nets and floats`,
  t.string`Where to camp`, t.string`Tar and varnish`, t.string`The regatta`, t.string`Foghorn signals`,
  t.string`Quayside market`, t.string`Rowing at night`, t.string`Herring years`, t.string`The summer kiosk`,
  t.string`Small boat radios`, t.string`Lichen on granite`,
];

export const MANY_PROFILES: readonly Profile[] = [
  {
    ...PROFILES[0],
    tabs: [
      ...PROFILES[0].tabs,
      ...MORE.map((title, i) => tab(`more-${i}`, [{ ...PAGES[i % PAGES.length], title, address: `northlight.example/notes/${i + 1}` }])),
    ],
    current: "more-20",
  },
  PROFILES[1],
];
