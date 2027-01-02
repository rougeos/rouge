// The Trash's icon (T2884; trash-drawing.ts). `size` is as `FolderIcon`'s: the side of the box, of
// which the drawing's tile takes 832 of 1024.
//
// Its picture changes when a file goes in or it is emptied: the old one fades into the new one. With Reduce Motion it changes at once.
import { createContext, useContext, type FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { Image, useIsMotionReduced } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "./crossFade.tsx";
import { trashIcons } from "./drawn-icons.ts";
import { PICTURE } from "./folder-drawing.ts";
import type { TrashGlass } from "./trash-drawing.ts";
import { useDrawnIcons } from "./useDrawnIcons.ts";

//
// Props.
//

export interface TrashIconProps {
  /** Each side, in points. */
  readonly size: number;
  readonly isFull: boolean;
  /** Its name, where nothing beside the icon says it; otherwise the icon is hidden from assistive
   *  technology. */
  readonly label?: Text;
  readonly testID?: string;
}

//
// Constants.
//

/** How much the wall lets through, for the design round that chooses it: the canvas sets it round the
 *  real dock. */
export const TrashGlassContext = createContext<TrashGlass>("slight");

//
// Style.
//

const Place = tiwi.view`
  relative
  shrink-0
`;

const Box = tiwi.view`
  relative
  shrink-0
`;

const Picture = tiwi(Image)`
  absolute
`;

//
// Component.
//

export const TrashIcon: FC<TrashIconProps> = props => {
  const { size, isFull, label, testID } = props;
  const glass = useContext(TrashGlassContext);
  const tile = (size * 832) / 1024, side = tile * PICTURE, over = (size - side) / 2;
  const state = isFull ? "full" : "empty";
  const picture = useDrawnIcons(tile)(trashIcons[glass][state], false);
  const isStill = useIsMotionReduced();
  const drawn = <Picture source={{ pixels: picture }} isDecorative style={{ abs: [over, over], w: side, h: side }} />;

  return (
    <Place role={label ? "image" : "none"} aria-label={label} style={{ w: size, h: size }} testID={testID}>
      {isStill ? drawn : (
        <CrossFade contentKey={`${glass}-${state}`} duration={200} blurFade="none" resize="instant" testID={testID && `${testID}-fade`}>
          <Box role="none" style={{ w: size, h: size }}>{drawn}</Box>
        </CrossFade>
      )}
    </Place>
  );
};
