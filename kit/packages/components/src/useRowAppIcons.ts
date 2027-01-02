// The app icons of a Table's rows or an IconGrid's items (`app`): which picture each draws, read through the
// store that `<AppIcon>` reads (useAppIcons.ts).
import { controller, type DecodedImage } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import { useRef } from "react";
import { iconKey } from "./app-icons.ts";
import { useAppIcons } from "./useAppIcons.ts";

//
// Constants.
//

/** The side of a table row's icon, in points (table.tsx, `ICON_SIZE`); a grid gives its own. */
const SIZE = 16;

//
// Controller.
//

/** A row's picture in each row's place: undefined for a row that names no app, null for one whose app
 *  has the plate. The same list while nothing in it changes; undefined where there is no `app`. */
export const useRowAppIcons = controller(function useRowAppIcons<T>(
  rows: readonly T[],
  appOf: ((row: T) => { readonly icon: AppIconFile | undefined } | undefined) | undefined,
  size = SIZE,
): readonly (DecodedImage | null | undefined)[] | undefined {
  // Read at each render, as `app` promises.
  const apps = appOf && rows.map(row => appOf(row));
  const keys = apps?.map(app => app?.icon && iconKey(app.icon, ""));
  const files = new Map(apps?.flatMap((app, i) => app?.icon ? [[keys![i]!, app.icon] as const] : []));
  const ids = [...files.keys()];
  // Another file object is the list of apps come again, and a failed one is read again.
  const held = useRef(files);
  if (files.size !== held.current.size || [...files].some(([id, file]) => held.current.get(id) !== file)) {
    held.current = files;
  }
  const { pictures } = useAppIcons(ids, held.current, size);
  const shown = apps?.map((app, i) => app && (keys![i] ? pictures.get(keys![i]!) ?? null : null));
  const last = useRef(shown);
  if (shown?.length !== last.current?.length || shown?.some((image, i) => image !== last.current![i])) {
    last.current = shown;
  }
  return last.current;
});
