// An app's icon once its pixels are there, or the plate in their place: the shapes and the shadow of
// `<AppIcon>` (appIcon.tsx), which draws it, and of a Table's rows, which are a template. So it uses
// no hook and returns one element, and what it draws depends on its props alone (docs/lists.md).
import type { FC, ReactNode } from "react";
import type { Text } from "@rouge-kit/intl";
import { Image, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { IconShape } from "./app-icons.ts";
import { AppIconStandIn } from "./appIconStandIn.tsx";

//
// Props.
//

interface AppIconPictureProps {
  /** A picture of `decodeAppIcon` and its `iconShape`; undefined for the plate. */
  readonly picture: { readonly image: DecodedImage; readonly shape: IconShape } | undefined;
  /** Each side of the box, in points. */
  readonly size: number;
  /** At half strength, with its tile, shadow or plate: in a table's disabled or absent row. */
  readonly isDimmed: boolean;
  /** Names the icon for assistive technology, where nothing beside it does. */
  readonly label?: Text;
  readonly className?: string;
  readonly testID?: string;
  /** What lies over the icon. */
  readonly children?: ReactNode;
}

//
// Style.
//

const Place = tiwi.view`
  relative
  shrink-0

  ${{
    dimmed: "opacity-50",
  }}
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

export const AppIconPicture: FC<AppIconPictureProps> = props => {
  const { picture, size, isDimmed, label, className, testID, children } = props;
  // Where our own icons have their tile.
  const margin = size * 96 / 1024;
  const tile = size - 2 * margin;
  const atTile = { abs: [margin, margin], w: tile, h: tile, radius: tile / 4 } as const;
  // A picture on the plain tile, whole.
  const whole = tile * 0.8;
  const isOnBack = picture !== undefined && picture.shape !== "square";

  return (
    <Place role={label ? "image" : "none"} aria-label={label} style={{ w: size, h: size }} className={className} testID={testID} $dimmed={isDimmed}>
      {picture === undefined ? <AppIconStandIn size={size} /> : undefined}
      {picture?.shape === "square" ? <Tile source={{ pixels: picture.image }} isDecorative style={atTile} /> : undefined}
      {isOnBack ? <Back role="none" $ground={picture.shape === "tile" ? "none" : "plain"} style={atTile} /> : undefined}
      {isOnBack ? <Picture source={{ pixels: picture.image }} isDecorative style={picture.shape === "tile" ? { abs: [0, 0], w: size, h: size } : { abs: [(size - whole) / 2, (size - whole) / 2], w: whole, h: whole }} /> : undefined}
      {children}
    </Place>
  );
};
