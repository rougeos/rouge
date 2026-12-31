// A popover, in the window's overlay layer (components.md, sections 4 and 13; docs/overlays.md).
// It appears and leaves on the standard motion (D229; the owner, 2026-12-23, T291: "For appearing
// and leaving, yes let's move to the spring."): it has its size and its place in its first frame,
// and it is gone for the pointer, the keys and assistive tools in the frame after it closes. Its
// controls are the regular size, also in a popover opened from a dialog
// (scale.ts, ControlSizeContext; the owner, 2026-12-21, T286: "in dialogs (not small popovers),
// let's use the large controls").
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";
import { BannerRoom } from "./banner-context.ts";
import { OnMaterial } from "./material-context.ts";
import { useInPreview } from "./preview.tsx";
import { ControlSizeContext, DEFAULT_SIZE } from "./scale.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface PopoverProps {
  /** The accessible name. */
  readonly label: Text;
  /** The key (test id) of the element it opens from. */
  readonly anchor: string;
  /** The control that asked for it, where that is not the anchor: focus goes back to it. */
  readonly opener?: string;
  readonly side?: "top" | "bottom" | "start" | "end";
  readonly align?: "start" | "center" | "end";
  /** The desktop's own, that holds a toolbar with a list under it: on the material, with a window's
   *  corners, nothing kept free at its edges, and as far from its anchor as a menu over an icon. On a
   *  screen too low for it, it is as high as there is room, and its list is to give way. */
  readonly isPanel?: boolean;
  readonly testID?: string;
  readonly children: ReactNode;
  /** Asked to close: a press outside, or Escape. */
  readonly onClose: () => void;
}

//
// Style.
//

// surface-1 (dark: surface-2), a hairline, radius 12, 12 pt inside, the soft short shadow (shadow-menu).
const Surface = tiwi.view`
  flex
  flex-col
  corner-continuous
  text-primary
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  enter-standard
  exit-standard

  ${{
    look: {
      popover: `
        p-3
        rounded-xl
        bg-surface-1
        dark:bg-surface-2
      `,
      panel: `
        overflow-hidden
        rounded-window
        bg-material
        backdrop-material
      `,
    },
  }}
`;

//
// Component.
//

/** Content beside the element it opens from, closed by a press outside or Escape. Render it
 *  while open. Focus goes inside, and back to the element when it closes. */
export const Popover: FC<PopoverProps> = props => {
  const { label, anchor, opener, side = "bottom", align = "center", isPanel = false, testID, children, onClose } = props;
  const isPreview = useInPreview();
  return (
    <Surface $look={isPanel ? "panel" : "popover"} overlay={{ anchor, opener, side, align, gap: isPanel ? 4 : 2, modal: !isPreview, fit: isPanel }} onDismiss={isPreview ? undefined : onClose} role="dialog" aria-label={label} testID={testID}>
      {/* An opaque one, opened from a control on the material, is not on it (material-context.ts). */}
      <OnMaterial.Provider value={isPanel}>
        {/* Over the window: no banner lies over what it holds (banner-context.ts). */}
        <BannerRoom.Provider value={undefined}>
          <ControlSizeContext.Provider value={DEFAULT_SIZE}>{children}</ControlSizeContext.Provider>
        </BannerRoom.Provider>
      </OnMaterial.Provider>
    </Surface>
  );
};
