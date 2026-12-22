// Where the person is in a window with pages inside a pane, and the way they came: the header
// navigation's controller (T545; kit/docs/app-structure.md). The place is a path of page ids, the
// area first; the window keeps the places it showed, in order, so that Back and Forward can walk
// them. Both are kept in the app's database, one row a window, so that a window reopens on the
// page it showed (D501, specs/10-reactive-data.md, "Reopening with work intact"). On the canvas
// the database is the entry's fixture, made new each time the entry opens.
//
// Two ways back, one of which the owner chooses with a pattern: `parent`, Back goes to the page
// that holds this one and there is no Forward (the hierarchy); `history`, Back and Forward walk
// the places shown, as Files and a browser do.
import { useMemo } from "react";
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";

//
// Types.
//

export type PagePath = readonly string[];

export type BackWay = "parent" | "history";

export interface PagePlaceController {
  /** The page shown, after the pages that hold it. */
  readonly path: PagePath;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  /** Shows a place: a page a row opens, an area, an ancestor, a search result. */
  readonly show: (path: PagePath) => void;
  readonly back: () => void;
  readonly forward: () => void;
}

//
// Constants.
//

/** The places a window keeps; older ones are dropped. */
const KEPT = 50;

//
// Controller.
//

export const usePagePlace = controller(function usePagePlace(windowId: string, way: BackWay, start: PagePath): PagePlaceController {
  const [row] = useLiveQuery<{ stack: string; at: number }>(
    "SELECT stack, at FROM page_places WHERE window = ?", [windowId], ["page_places"]);
  const kept = row?.stack;
  const stack = useMemo<readonly PagePath[]>(() => (kept === undefined ? [start] : JSON.parse(kept)), [kept]);
  const at = row?.at ?? 0;
  const path = stack[at] ?? start;

  const write = (places: readonly PagePath[], to: number) => getDb().run(
    "INSERT OR REPLACE INTO page_places (window, stack, at) VALUES (?, ?, ?)", [windowId, JSON.stringify(places), to], ["page_places"]);
  const show = (to: PagePath) => {
    if (to.join("/") === path.join("/")) {
      return;
    }
    const places = [...stack.slice(0, at + 1), to].slice(-KEPT);
    write(places, places.length - 1);
  };
  const canGoBack = way === "parent" ? path.length > 1 : at > 0;
  const canGoForward = way === "history" && at < stack.length - 1;
  const back = () => {
    if (!canGoBack) {
      return;
    }
    if (way === "parent") {
      show(path.slice(0, -1));
    } else {
      write(stack, at - 1);
    }
  };
  const forward = () => {
    if (canGoForward) {
      write(stack, at + 1);
    }
  };

  return { path, canGoBack, canGoForward, show, back, forward };
});
