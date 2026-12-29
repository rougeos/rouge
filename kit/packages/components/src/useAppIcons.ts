// The icons of many installed apps as pixels, for the rows of a table or a list, which take a
// picture and no component. One icon alone is `<AppIcon>`'s (appIcon.tsx); both share one store, so
// an icon shown in both is decoded once.
import { controller, useDisplayScale, type DecodedImage } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import { useCallback, useEffect, useRef, useSyncExternalStore } from "react";
import { appIcons, decodedSide, iconKey } from "./app-icons.ts";

//
// Types.
//

export interface AppIconsController {
  /** The icons that are decoded, at another size than asked for while that one is read, by their apps' ids. The same map until one comes, goes or is drawn
   *  anew, and the same picture for the same icon. An app with no icon, a broken one or one still to
   *  be decoded is not in it: its row shows a stand-in. */
  readonly pictures: ReadonlyMap<string, DecodedImage>;
}

//
// Controller.
//

/** `ids` are the apps shown, in any order and each once; `icons` is what `apps.names` gives, an
 *  empty map before it does. `size` is in points. */
export const useAppIcons = controller(function useAppIcons(
  ids: readonly string[],
  icons: ReadonlyMap<string, AppIconFile>,
  size: number,
): AppIconsController {
  const side = decodedSide(size, useDisplayScale());
  const wanted = ids.flatMap(id => {
    const icon = icons.get(id);
    return icon ? [{ id, icon }] : [];
  });

  // Rows sorted anew, or a new reading of the same apps, show the same icons.
  const show = useCallback((onRead: () => void) => {
    const stops = wanted.map(({ icon }) => appIcons.show(icon, side, onRead));
    return () => stops.forEach(stop => stop());
  }, [JSON.stringify(wanted.map(({ icon }) => iconKey(icon, side)).sort())]);

  // Another map is the list come again.
  useEffect(() => wanted.forEach(({ icon }) => appIcons.tryAgain(icon, side)), [icons, side]);

  const last = useRef<ReadonlyMap<string, DecodedImage>>(new Map());
  const pictures = useSyncExternalStore(show, () => {
    const now = new Map(wanted.flatMap(({ id, icon }) => {
      // One kept at another size is drawn while this one is read, as `<AppIcon>` does (T2462).
      const image = appIcons.image(icon, side) ?? appIcons.anyImage(icon);
      return image ? [[id, image] as const] : [];
    }));
    const isSame = now.size === last.current.size && [...now].every(([id, image]) => last.current.get(id) === image);
    if (!isSame) {
      last.current = now;
    }
    return last.current;
  });

  return { pictures };
});
