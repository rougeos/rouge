// An app's icon, the same in every place that shows one (T2330): the launcher, the dock, the app
// switcher, a notice, a question, a store.
//
//   <AppIcon icon={installed.icons.get(id)} size={48} />
//
// `icon` is the file that `apps.names` (@rouge-kit/system) gives, undefined for an app with none, or
// a picture that the app has from somewhere else (`decodeAppIcon`). `size` is the side of the box.
// Our own icons are drawn with a margin in it: their tile is 832 of 1024 wide.
//
// The picture is drawn as it is, with nothing cut away or framed: a round icon stays round, and a
// margin or a shadow of its own stays. One exception (T508, the owner: "Make sure the app icons use
// curvature continuity, like our dock icons"): a picture that is opaque into all four corners is made
// to be rounded by whoever shows it, so it is given our tile, shape and shadow.
//
// A file is another app's, so its pixels come from the base's confined decoder (useAppIcon.ts).
// The place has its size from the first frame, so nothing moves when the icon arrives.
import type { FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { Image, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { isSquareIcon } from "./app-icons.ts";
import { AppIconStandIn } from "./appIconStandIn.tsx";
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
// Style.
//

const Place = tiwi.view`
  relative
  shrink-0
`;

const Picture = tiwi(Image)`
  absolute
  inset-0
`;

const Tile = tiwi(Image)`
  absolute
  corner-continuous
  shadow-[0_1px_2px_rgb(0_0_0/0.3)]
`;

//
// Component.
//

export const AppIcon: FC<AppIconProps> = props => {
  const { icon, size, isNotResponding, label, className, testID } = props;
  const file = icon && "folder" in icon ? icon : undefined;
  const { image: read } = useAppIcon(file, size);
  const image = icon && "folder" in icon ? read : icon;
  const isSquare = image !== undefined && isSquareIcon(image);
  // Where our own icons have their tile.
  const margin = size * 96 / 1024;
  const tile = size - 2 * margin;

  return (
    <Place role={label ? "image" : "none"} aria-label={label} style={{ w: size, h: size }} className={className} testID={testID}>
      {image === undefined ? <AppIconStandIn size={size} />
        : isSquare ? <Tile source={{ pixels: image }} isDecorative style={{ abs: [margin, margin], w: tile, h: tile, radius: tile / 4 }} />
        : <Picture source={{ pixels: image }} isDecorative />}
      {isNotResponding ? <AppIconVeil file={image !== undefined && !isSquare ? file : undefined} size={size} /> : undefined}
    </Place>
  );
};
