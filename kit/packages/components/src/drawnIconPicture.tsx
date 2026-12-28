// The picture of a drawn icon (drawn-icons.ts) in a row or a tile: over the box that a sign would
// take and centered on it, a little larger, for the drawing's shadow. It has the drawing's own outline,
// and so no corner and no hairline, which a thumbnail has.
//
// A row selected in the accent has two: the pale one, and the ordinary one for a window that is not
// active, where the row is gray. The core shows the one or the other, in the frame that turns the row.
import type { FC } from "react";
import { Image, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PICTURE } from "./folder-drawing.ts";

//
// Props.
//

interface DrawnIconPictureProps {
  /** From `useDrawnIcons`, or the field of a row's record that has it. */
  readonly picture: DecodedImage;
  /** The side of the icon's box, in points. */
  readonly size: number;
  /** In which windows it shows. */
  readonly windows: "all" | "active" | "inactive";
  readonly testID: string;
}

//
// Style.
//

const Picture = tiwi(Image)`
  shrink-0

  ${{
    windows: {
      all: "",
      active: "inactive:hidden",
      inactive: `
        hidden
        inactive:block
      `,
    },
  }}
`;

//
// Component.
//

export const DrawnIconPicture: FC<DrawnIconPictureProps> = props => {
  const { picture, size, windows, testID } = props;
  const side = size * PICTURE, over = (size - side) / 2;

  return (
    <Picture
      source={{ pixels: picture }}
      isDecorative
      $windows={windows}
      style={{ w: side, h: side, mt: over, mr: over, mb: over, ml: over }}
      testID={testID}
    />
  );
};
