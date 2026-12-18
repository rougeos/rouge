// The app grid prototype's English strings (D75: strings live here, not in the components).
export const strings = {
  apps: "Apps",
  allApps: "All Apps",
  search: "Search",
  searchApps: "Search Apps",
  typeToSearch: "Type to Search",
  noMatch: (query: string) => `No apps match “${query}”`,
  noMatchHint: "Files, arithmetic and units are the quick launcher’s (T143).",
  /** A group's name for assistive technology. */
  folder: (name: string, count: number) => `${name}, folder, ${count} ${count === 1 ? "app" : "apps"}`,
  page: (n: number, of: number) => `Page ${n} of ${of}`,
  pages: "Pages",
  /** The dock's button that opens the panel candidates. */
  openApps: "Apps",
  categories: "Categories",
  everything: "All",
  category: {
    system: "System",
    productivity: "Productivity",
    creativity: "Creativity",
    media: "Music and Video",
    reading: "Information and Reading",
    games: "Games",
    utilities: "Utilities",
    development: "Developer Tools",
  },
  /** What the canvas shows when an app is "opened". */
  opened: (name: string) => `Opened: ${name}`,
  appResults: "Apps",
};
