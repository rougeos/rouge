// The combined launcher's apps for the quick launcher's search (T219): the app grid's set, as the
// launcher's catalog writes an app, so that what is typed finds the apps the grid shows and not
// the launcher's own made-up forty. One object per app and set, made once, so the results list
// can tell by identity which rows did not change (launcher/catalog.ts). The grid's ten tints
// become the results' eight hues (purple is violet, indigo blue, yellow orange): a row's tile is
// 22 pt, where the difference does not read.
import type { Hue, LauncherApp as SearchApp } from "../launcher/catalog.ts";
import type { AppSet, LauncherApp, Tint } from "./apps.ts";

//
// Constants.
//

const HUE: Record<Tint, Hue> = {
  blue: "blue", green: "green", red: "red", orange: "orange", yellow: "orange",
  purple: "violet", pink: "pink", teal: "teal", indigo: "blue", gray: "gray",
};

const made = new Map<AppSet, { readonly apps: readonly SearchApp[]; readonly byId: ReadonlyMap<string, LauncherApp> }>();

//
// Functions.
//

function madeFor(set: AppSet) {
  let m = made.get(set);
  if (!m) {
    m = {
      apps: set.apps.map((a): SearchApp => ({ id: `app-${a.id}`, kind: "app", title: a.name, detail: "Application", icon: a.icon, hue: HUE[a.tint], keywords: [], launches: 0 })),
      byId: new Map(set.apps.map(a => [`app-${a.id}`, a])),
    };
    made.set(set, m);
  }
  return m;
}

/** The set's apps as the launcher's search reads them. */
export const searchAppsOf = (set: AppSet): readonly SearchApp[] => madeFor(set).apps;

/** The grid's app behind a result's id, if the row is an app of the set. */
export const gridAppOf = (set: AppSet, id: string): LauncherApp | undefined => madeFor(set).byId.get(id);
