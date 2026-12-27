// The places the window goes back and forward through: made up, each with a color of its own so
// that a change of page is seen.

export type PlaceTint = "sky" | "emerald" | "amber" | "rose" | "violet";

export interface Place {
  readonly name: string;
  readonly tint: PlaceTint;
  readonly folders: readonly string[];
}

export const PLACES: readonly Place[] = [
  { name: "Library", tint: "sky", folders: ["Coast survey", "Harbor plans", "Field notes", "Maps", "Letters", "Receipts", "Recordings", "Drafts", "Archive", "Shared", "Templates", "Old projects", "Reading", "Sketches"] },
  { name: "Coast Survey", tint: "emerald", folders: ["North beach", "South beach", "Tide tables", "Permits", "Cliff path", "Boat trips", "Weather", "Volunteers", "Equipment", "Budget", "Reports", "Contacts", "Photos to sort", "Handouts"] },
  { name: "North Beach", tint: "amber", folders: ["Dunes", "Groynes", "Car park", "Spring visit", "Summer visit", "Autumn visit", "Winter visit", "Profiles", "Samples", "Birds", "Litter counts", "Access", "Signs", "Old maps"] },
  { name: "Dunes", tint: "rose", folders: ["Fences", "Grass planting", "Footpaths", "East end", "West end", "Heights", "Soil", "Closed areas", "Before and after", "Storm of March", "Marker posts", "Measurements", "Notes", "To print"] },
  { name: "Fences", tint: "violet", folders: ["Row 1", "Row 2", "Row 3", "Row 4", "Row 5", "Repairs", "Materials", "Suppliers", "Drawings", "Work days", "Costs", "Letters", "Thanks", "Next year"] },
];
