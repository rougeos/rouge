// The shape of an installed app's icon in black, for the veil of an app that does not answer. It is
// read only for such an app, once for an icon and a size.
import { controller, useDisplayScale, type DecodedImage } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import { useCallback, useSyncExternalStore } from "react";
import { appIconVeils, decodedSide } from "./app-icons.ts";

//
// Types.
//

export interface AppIconVeilController {
  /** The shape, once it is decoded; none for no icon. */
  readonly image: DecodedImage | undefined;
}

//
// Controller.
//

/** `size` is in points, as for `useAppIcon`. */
export const useAppIconVeil = controller(function useAppIconVeil(icon: AppIconFile | undefined, size: number): AppIconVeilController {
  const side = decodedSide(size, useDisplayScale());

  const show = useCallback(
    (onRead: () => void) => icon ? appIconVeils.show(icon, side, onRead) : () => {},
    [icon?.folder, icon?.file, icon?.stamp, side],
  );
  const image = useSyncExternalStore(show, () => icon && appIconVeils.image(icon, side));

  return { image };
});
