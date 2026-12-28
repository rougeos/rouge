// An app's icon, the same in every place that shows one (T2330): the launcher, the dock, the app
// switcher, a notice, a question, a store.
//
//   <AppIcon icon={installed.icons.get(id)} size={48} />
//
// `icon` is the file that `apps.names` (@rouge-kit/system) gives, undefined for an app with none, or
// a picture that the app has from somewhere else (`decodeAppIcon`). `size` is the side of the box.
// Our own icons are drawn with a margin in it: their tile is 832 of 1024 wide.
//
// Every icon has our tile's shape and our one shadow, whoever made the app (T2392). How a picture
// gets it is told from its pixels as it is decoded (`decodeAppIcon`): a full square is scaled into
// the tile (T508, the owner: "Make sure the app icons use curvature continuity, like our dock
// icons"), one opaque over the whole tile is cut to it, and any other is shown whole on a plain tile,
// at 80% of its side.
//
// A file is another app's, so its pixels come from the base's confined decoder (useAppIcon.ts).
// The place has its size from the first frame, so nothing moves when the icon arrives.
import type { FC } from "react";
import type { Text } from "@rouge-kit/intl";
import type { DecodedImage } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import { iconShape } from "./app-icons.ts";
import { AppIconPicture } from "./appIconPicture.tsx";
import { AppIconVeil } from "./appIconVeil.tsx";
import { useAppIcon } from "./useAppIcon.ts";

//
// Props.
//

export interface AppIconProps {
  /** Undefined for an app with none. */
  readonly icon: AppIconFile | DecodedImage | undefined;
  /** Each side, in points. */
  readonly size: number;
  /** The app does not answer: its icon is darkened, in its own shape, with a spinner (D202). */
  readonly isNotResponding?: boolean;
  /** The app's name, where nothing beside the icon says it; otherwise the icon is hidden from
   *  assistive technology. */
  readonly label?: Text;
  readonly className?: string;
  readonly testID?: string;
}

//
// Component.
//

export const AppIcon: FC<AppIconProps> = props => {
  const { icon, size, isNotResponding, label, className, testID } = props;
  const file = icon && "folder" in icon ? icon : undefined;
  const { image: read } = useAppIcon(file, size);
  const image = icon && "folder" in icon ? read : icon;

  return (
    <AppIconPicture picture={image && { image, shape: iconShape(image) }} size={size} isDimmed={false} label={label} className={className} testID={testID}>
      {isNotResponding ? <AppIconVeil size={size} /> : undefined}
    </AppIconPicture>
  );
};
