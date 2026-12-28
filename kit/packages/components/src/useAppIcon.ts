// An installed app's icon as pixels, for the place that shows it: decoded off the component's own
// code, so that a canvas entry or a test puts a picture of its own there (`fake(useAppIcon, …)`;
// kit/docs/app-structure.md).
import { controller, useDisplayScale, type DecodedImage } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import { useCallback, useEffect, useSyncExternalStore } from "react";
import { appIcons, decodedSide } from "./app-icons.ts";

//
// Types.
//

export interface AppIconController {
  /** The icon, once it is decoded: in the first frame if it is kept, and at another size than asked
   *  for while that one is read. There is none for an app with no icon or a broken one, and outside
   *  Linux, where nothing decodes. */
  readonly image: DecodedImage | undefined;
}

//
// Controller.
//

/** `size` is in points: the icon is decoded for the display that it is shown on. */
export const useAppIcon = controller(function useAppIcon(icon: AppIconFile | undefined, size: number): AppIconController {
  const side = decodedSide(size, useDisplayScale());

  // By what the icon is and not by its object, which is another in each value of `apps.names`.
  const show = useCallback(
    (onRead: () => void) => icon ? appIcons.show(icon, side, onRead) : () => {},
    [icon?.folder, icon?.file, icon?.stamp, side],
  );
  const image = useSyncExternalStore(show, () => icon && (appIcons.image(icon, side) ?? appIcons.anyImage(icon)));

  // Another object is the list come again.
  useEffect(() => {
    if (icon) {
      appIcons.tryAgain(icon, side);
    }
  }, [icon, side]);

  return { image };
});
