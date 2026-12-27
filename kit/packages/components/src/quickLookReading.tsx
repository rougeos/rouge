// The reading of one item's picture, for as long as the panel needs it (quickLook.tsx): it draws
// nothing. The panel mounts one for the item it waits for and keeps the one whose picture it shows,
// each keyed by its item's id. Unmounted, a reading still going on stops, and a picture is let go.
import { useLayoutEffect, type FC } from "react";
import type { QuickLookItem } from "./quickLook.tsx";
import { useQuickLookPicture, type QuickLookPictureController } from "./useQuickLookPicture.ts";

//
// Props.
//

interface QuickLookReadingProps {
  readonly item: QuickLookItem;
  /** The picture, or why there is none. */
  readonly onRead: (result: QuickLookPictureController) => void;
}

//
// Component.
//

export const QuickLookReading: FC<QuickLookReadingProps> = props => {
  const { item, onRead } = props;
  const { picture, failure } = useQuickLookPicture(item);

  // Before the frame: a picture that is there at once is in the panel's first one.
  useLayoutEffect(() => {
    if (picture || failure) {
      onRead({ picture, failure });
    }
  }, [picture, failure]);

  return undefined;
};
