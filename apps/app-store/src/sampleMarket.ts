import { sampleIcon } from "./sampleIcon.ts";
import * as art from "./storeArt.ts";
import type { Examples, Listing } from "./useMarket.ts";

const starts = "Acorn Alpine Alder Alto Amber Apricot Arctic Ash Atlas Aurora Autumn Basin Birch Bloom Blue Breeze Brook Cedar Cherry Cirrus Citrine Clear Cloud Clover Coast Cobra Copper Cobalt Coral Cove Crest Dawn Day Drift Echo Elm Ember Fern Finch Fir Fjord Flint Flora Fog Forest Fox Frost Glass Glow Gold Grove Hazel Hill Indigo Ink Iris Ivy Jasper Kite Lake Leaf Lemon Lilac Lime Linen Lotus Luna Maple Marble Meadow Mint Moss North Oak Ocean Olive Opal Orchid Otter Peak Pearl Pine Plum Polar Pond River Rose Sage Salt Sand Sea Sky Snow Solar South Spring Spruce Stone Sun Tide Violet West Wild Winter".split(" ");
// Keep the alphabetized directory varied as well as the topical sets.
const imprints = "Abacus Abbey Above Accent Acme Acorn Across Act Active Ada Adept Adrift Advance Aerial Aero Aether Afterglow Agate Air Airship Alchemy Alder Aleph Alto Amber Amble Amethyst Anchor Anvil Apex Applewood April Arcade Arch Arctic Aria Arrow Ash Aspen Atlas Atom Audio Aura Aurora Autumn Avalon Azure Basin Bay Beam Beech Berry Birch Blue Bolt Book Brass Breeze Bridge Brook Brush Cabin Cedar Central Chalk Clear Cloud Clover Coast Comet Coral Cove Craft Creek Dawn Day Delta Dew Drift Echo".split(" ");
const studios = ["Workshop", "Studio", "Collective", "Works", "Labs", "House"];
const groups = [
  "Canvas Sketch Palette Ink Brush Draw Paper Type Mosaic Layer",
  "Lens Focus Camera Film Frame Light Reel Cut Color Motion",
  "Sound Track Beats Synth Loop Radio Chord Echo Music Mix",
  "Planner Tasks Ledger Desk Lists Journal Timer Calendar Flow Notes",
  "Guide Nature Cards Tutor World Scholar Sky Explorer Study Science",
  "Quest Town Puzzle Islands Journey Manor Kingdom Valley Arcade Trail",
  "Code Shell Editor Studio Text Console Script Diff Build Debug",
  "Clock Tools Measure Units Zip Status Clean Converter Watch Meter",
];
const blurbs = [
  ["Draw on a textured canvas", "Sketch in soft pencil", "Mix custom color palettes", "Practice brush lettering", "Paint with watercolor", "Draw precise vector curves", "Cut and assemble a collage", "Design your own typeface", "Make a tile pattern", "Compose layered posters"],
  ["Develop raw photos", "Sharpen details in a portrait", "Control a studio camera", "Give photos a film finish", "Create photo borders", "Balance shadows and highlights", "Assemble a showreel", "Edit clips on a timeline", "Match color between shots", "Animate keyframes"],
  ["Sculpt sounds with effects", "Record layered tracks", "Program a beat", "Play a polyphonic synthesizer", "Loop a live performance", "Tune in to independent stations", "Find chords for a melody", "Build delay and reverb effects", "Write and arrange sheet music", "Mix a set for a live show"],
  ["Plan the week ahead", "Break a project into tasks", "Track everyday expenses", "Keep work in one place", "Share your shopping list", "Write a daily reflection", "Set a focus timer", "Schedule your next meeting", "Draw a project timeline", "Collect thoughts and ideas"],
  ["Plan a nature walk", "Identify birds by their calls", "Review a deck of flash cards", "Practice a language", "Explore a world atlas", "Organize research papers", "Find constellations at night", "Tour a virtual museum", "Prepare for exams", "Try a physics experiment"],
  ["Solve a forest mystery", "Build a miniature town", "Connect a field of tiles", "Sail between islands", "Lead a caravan across the hills", "Find clues in an old house", "Defend a hillside castle", "Run a quiet farm", "Race through neon streets", "Map a hidden trail"],
  ["Browse a codebase", "Manage shell profiles", "Write scripts in a split view", "Build a desktop app", "Compare blocks of text", "Follow a service log", "Automate development tasks", "Review changes side by side", "Organize build tasks", "Step through a program"],
  ["Check multiple time zones", "Pin tools to the desktop", "Measure objects on screen", "Convert units of length", "Create and extract archives", "Watch activity at a glance", "Find duplicate downloads", "Convert common file formats", "Set a countdown", "Measure sound levels"],
];
const picks: readonly [string,string,string,number,string][] = [
  ["Star Atlas", "Northlight", "An interactive guide to the stars", 4, "Find Saturn in tonight’s sky, trace the stars of Orion or travel forward to the next meteor shower. Save a list of objects to look for on your next clear night."],
  ["Fresco", "Studio Fold", "Sketch, paint and illustrate", 0, "Turn a rough sketch into a finished illustration with textured brushes, layers and a palette mixed from your favorite colors."],
  ["Waveform", "Signal Works", "Record and edit audio", 2, "Record a podcast or layer a new song, then trim each track down to the beat. Export the mix as a single file."],
  ["Tally", "Good Day", "Plan your day", 3, "Collect tasks in lists, set reminders and decide what to focus on today."],
  ["Prism", "Iris Studio", "Fine-tune your photos", 1, "Refine shadows and highlights, crop a photo and save the look to apply to a whole series."],
  ["Paperplane", "Jetty", "Email without the clutter", 3, "Read email from all your accounts in one place and turn important messages into reminders."],
  ["Flicker", "Signal Works", "Cut and splice video clips", 1, "Build a film from short clips, arrange the soundtrack and export the finished cut."],
  ["Field Notes", "Northlight", "Identify local wildlife", 4, "Learn how to identify local species from their markings. Build a personal record of your walks."],
  ["Prompt", "Oriel", "A fast, flexible terminal", 6, "Save a layout for each project and work across several shells at once."],
  ["Margin", "Linen", "Capture a thought or a whole story", 3, "Collect quick ideas and develop longer pieces with outlines, tags and distraction-free writing."],
  ["Shellfold", "Oriel", "A terminal with split panes", 6, "Run your shells side by side and keep a layout for each project."],
  ["Lathe", "Northlight", "Edit and run your code", 6, "A small code editor. Open a folder, edit its files and run them from the same window."],
];
const requests = [
  ["shared=network;", "devices=dri;"], ["sockets=wayland;", "devices=dri;"], ["sockets=pulseaudio;"],
  [], ["filesystems=xdg-pictures:ro;"], ["shared=network;"], ["sockets=pulseaudio;", "devices=dri;"],
  undefined, ["filesystems=home;"], ["[Session Bus Policy] org.example.Print=talk"],
];

export function sampleMarket(): Examples {
  const items = Array.from({ length: 4898 }, (_, i): Listing => {
    // A coprime stride distributes the compound names across topics and publishers.
    const key = (i * 7919) % (starts.length * 80);
    const topic = key % 8;
    const words = groups[topic];
    const variant = Math.floor(key / 8) % 10;
    const product = words.split(" ")[variant];
    const root = Math.floor(key / 80);
    const imprint = imprints[key];
    const brand = root !== 0 ? starts[root] : starts.includes(imprint) ? `${imprint}well` : imprint;
    const [name, publisher, summary, category, description] = picks[i] ?? [
      `${brand} ${product}`,
      `${starts[(i * 23 + 17) % starts.length]} ${studios[i % studios.length]}`,
      blurbs[topic][variant], topic, undefined,
    ];
    return {
      id: `org.example.${name.replaceAll(" ", "")}`,
      name, publisher, summary, category, description,
      mustCloseToUpdate: name === "Paperplane",
      hostCommands: name === "Shellfold" ? "needed" : name === "Lathe" ? "optional" : undefined,
      // The terminal and the editor wear icons that say what they are.
      icon: sampleIcon(name === "Shellfold" ? 9 : name === "Lathe" ? 5 : i),
      requests: requests[i < 10 ? i : category === 2 && variant === 5 ? 0 : [1,4,2,3,0,1,8,3][category]],
      version: `${2 + (i % 5)}.${(i + 4) % 10}`,
      size: 48 + (i * 79) % 218,
    };
  });
  const categories = groups.map((_, topic) => {
    const entries = items.filter(app => app.category === topic);
    // Two independent sample lists per subject. Neither order is a live popularity signal.
    return {
      picks: topic === 4
        ? [items[9], entries[12], entries[15], items[3], entries[10], entries[16], entries[14], entries[17], entries[11], entries[19]]
        : entries.slice(10, 20),
      chart: [0, 5, 2, 8, 1, 7, 4, 9, 3, 6].map(i => entries[i]),
    };
  });
  return {
    art,
    items,
    categories,
    picks: items.slice(1, 10),
    // Fictional weekly chart, independent of the editorial order.
    chart: [4, 7, 5, 1, 2, 0, 9, 8, 3, 6].map(index => items[index]),
    initial: {
      [items[2].id]: "ready", [items[3].id]: "installed",
      [items[5].id]: "new", [items[6].id]: "blocked", [items[9].id]: "installed",
    },
    recent: [
      { app: items[2], daysAgo: 0 },
      { app: items[9], daysAgo: 1 },
    ],
  };
}
