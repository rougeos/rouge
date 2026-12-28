// A popover, in the window's overlay layer (components.md, sections 4 and 13; docs/overlays.md).
// It appears and leaves on the standard motion (D229; the owner, 2026-12-23, T291: "For appearing
// and leaving, yes let's move to the spring."): it has its size and its place in its first frame,
// and it is gone for the pointer, the keys and assistive tools in the frame after it closes. Its
// controls are the regular size, also in a popover opened from a dialog
// (scale.ts, ControlSizeContext; the owner, 2026-12-21, T286: "in dialogs (not small popovers),
// let's use the large controls").
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";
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
  readonly side?: "top" | "bottom" | "start" | "end";
  readonly align?: "start" | "center" | "end";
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
  p-3
  rounded-xl
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  text-primary
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  enter-standard
  exit-standard
`;

//
// Component.
//

/** Content beside the element it opens from, closed by a press outside or Escape. Render it
 *  while open. Focus goes inside, and back to the element when it closes. */
export const Popover: FC<PopoverProps> = props => {
  const { label, anchor, side = "bottom", align = "center", testID, children, onClose } = props;
  const isPreview = useInPreview();
  return (
    <Surface overlay={{ anchor, side, align, gap: 4, modal: !isPreview }} onDismiss={isPreview ? undefined : onClose} role="dialog" aria-label={label} testID={testID}>
      {/* Opaque: a popover opened from a control on the material is not on it (material-context.ts). */}
      <OnMaterial.Provider value={false}>
        <ControlSizeContext.Provider value={DEFAULT_SIZE}>{children}</ControlSizeContext.Provider>
      </OnMaterial.Provider>
    </Surface>
  );
};
