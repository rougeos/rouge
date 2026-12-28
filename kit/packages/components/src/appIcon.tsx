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
import { Image, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { iconShape } from "./app-icons.ts";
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
`;

// The tile under a picture that is not all of it: the shadow of one cut to it, and the ground of one
// shown whole on it.
const Back = tiwi.view`
  absolute
  corner-continuous
  shadow-[0_1px_2px_rgb(0_0_0/0.3)]

  ${{
    ground: {
      none: "",
      plain: `
        bg-[#ebecef]
        dark:bg-[#3a3b40]
      `,
    },
  }}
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
  const shape = image && iconShape(image);
  // Where our own icons have their tile.
  const margin = size * 96 / 1024;
  const tile = size - 2 * margin;
  const atTile = { abs: [margin, margin], w: tile, h: tile, radius: tile / 4 } as const;
  // A picture on the plain tile, whole.
  const whole = tile * 0.8;

  return (
    <Place role={label ? "image" : "none"} aria-label={label} style={{ w: size, h: size }} className={className} testID={testID}>
      {image === undefined ? <AppIconStandIn size={size} />
        : shape === "square" ? <Tile source={{ pixels: image }} isDecorative style={atTile} />
        : (
          <>
            <Back role="none" $ground={shape === "tile" ? "none" : "plain"} style={atTile} />
            <Picture source={{ pixels: image }} isDecorative style={shape === "tile" ? { abs: [0, 0], w: size, h: size } : { abs: [(size - whole) / 2, (size - whole) / 2], w: whole, h: whole }} />
          </>
        )}
      {isNotResponding ? <AppIconVeil size={size} /> : undefined}
    </Place>
  );
};
