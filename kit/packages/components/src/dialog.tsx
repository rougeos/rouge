// A dialog, in the window's overlay layer (components.md, sections 4 and 13; docs/overlays.md).
// It does not move in or out: it is complete in the frame it appears and gone in the frame after
// it closes (D70).
//
// Two guidelines of the owner's, 2026-12-21 (T286): "in dialogs (not small popovers), let's use
// the large controls. Also, let's have the title stay on one line (fixed), and let's have the
// variable part (e.g. file name) be in the description."
//   - Every control in the dialog that is given no size is large, its own buttons included
//     (scale.ts, ControlSizeContext); a size written on a control wins, and a popover opened
//     inside the dialog is regular again.
//   - The title is one line: a short, fixed phrase with no variable in it, so that it is the same
//     length in every use and is translated as one message ("Delete File?", "Rename", "New
//     Task"). A title too long for the dialog is cut at its end, never wrapped; the whole of it
//     stays the dialog's accessible name. The variable part (a file's name, a count, a person)
//     goes in the description: "“Quarterly Report.pdf” will be deleted. You can't undo this."
//
// It is never taller than the window less 16 pt above and below (T860). The title and the buttons
// always stay in view; what is between them scrolls when it does not fit, with our scroll bar and a
// fade where there is more. The scrolling part is as wide as the panel and holds the gaps above and
// below its content, so that it cuts no focus ring and its bar runs from the first line to the last.
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";
import { Button } from "./button.tsx";
import { OnMaterial } from "./material-context.ts";
import { useInPreview } from "./preview.tsx";
import { ControlSizeContext, DIALOG_SIZE } from "./scale.ts";
import { t, type Text } from "@rouge-kit/intl";

//
// Props.
//

export interface DialogProps {
  /** A short, fixed phrase, one line: no file name, count or person in it (see above). */
  readonly title: Text;
  /** Where the variable part goes: what is acted on, and what follows. */
  readonly description?: Text;
  /** The default button's label (default: "OK"); Return presses it. */
  readonly confirmLabel?: Text;
  /** The cancel button's label (default: "Cancel"); Escape presses it. */
  readonly cancelLabel?: Text;
  /** The default button cannot be pressed (an incomplete form). */
  readonly isConfirmDisabled?: boolean;
  /** A destructive confirmation: the default button is then Cancel, as the Mac's guidelines ask. */
  readonly isDestructive?: boolean;
  readonly isWide?: boolean;
  readonly testID?: string;
  readonly children?: ReactNode;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}

//
// Style.
//

// The scrim over the window, centring the panel; its padding is the room the panel leaves above and
// below.
const Scrim = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
  py-4
  bg-scrim
`;

// surface-1 (dark: surface-2), a 0.5 pt line-2 edge, radius 20, the dialog shadow; 16 pt sides
// and bottom, 14 pt top. The sides are its parts' own: the middle runs to the panel's edges.
const Panel = tiwi.view`
  flex
  flex-col
  max-h-full
  pt-3.5
  pb-4
  rounded-[20px]
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  text-primary
  border-hairline
  border-line-2
  shadow-dialog

  ${{
    width: {
      regular: "w-96",
      wide: "w-[512px]",
    },
  }}
`;

// One line, cut at its end when too long (the owner, 2026-12-21: "let's have the title stay on
// one line (fixed)").
const Title = tiwi.text`
  shrink-0
  mx-4
  text-xl
  font-semibold
  truncate
`;

// What is between the title and the buttons. At rest at an end it has no fade there, so a dialog
// that fits is drawn with none.
const Middle = tiwi.scroll`
  flex
  flex-col
  shrink
  gap-3
  px-4
  pb-4
  scroll-fade
  scroll-fade-min-0

  ${{
    first: {
      description: "pt-2",
      body: "pt-3",
    },
  }}
`;

const Description = tiwi.text`
  shrink-0
  text-sm
  text-secondary
  whitespace-normal
`;

const Body = tiwi.view`
  flex
  flex-col
  shrink-0
  gap-2
`;

const Actions = tiwi.view`
  flex
  flex-row
  justify-end
  shrink-0
  gap-2
  mx-4

  ${{
    spaced: "mt-4",
  }}
`;

//
// Component.
//

/** A modal question: the window behind is dimmed and inert until it is answered. Render it while
 *  open. Its controls are large unless given a size; its title is one line. In a window too low
 *  for it, what is between the title and the buttons scrolls. Focus goes to its
 *  first control and stays inside; Return presses the default button, Escape the cancel button;
 *  focus goes back to where it was when it closes. In a preview it draws in place, over its
 *  container, and is not modal. */
export const Dialog: FC<DialogProps> = props => {
  const {
    title, description, confirmLabel = t`OK`, cancelLabel = t`Cancel`, isConfirmDisabled, isDestructive, isWide, testID,
    children, onConfirm, onCancel,
  } = props;
  const isPreview = useInPreview();
  const hasMiddle = !!description || !!children;
  return (
    <Scrim overlay={isPreview ? undefined : { modal: true, outside: false }} onDismiss={onCancel} testID={testID && `${testID}-scrim`}>
      <Panel $width={isWide ? "wide" : "regular"} role="dialog" aria-label={title} testID={testID}>
        {/* Opaque: a dialog put up from a control on the material is not on it (material-context.ts). */}
        <OnMaterial.Provider value={false}>
          <ControlSizeContext.Provider value={DIALOG_SIZE}>
            <Title>{title}</Title>
            {hasMiddle ? (
              <Middle $first={description ? "description" : "body"} testID={testID && `${testID}-middle`}>
                {description ? <Description>{description}</Description> : undefined}
                {children ? <Body>{children}</Body> : undefined}
              </Middle>
            ) : undefined}
            <Actions $spaced={!hasMiddle}>
              <Button isCancel isDefault={isDestructive} onPress={onCancel} testID={testID && `${testID}-cancel`}>{cancelLabel}</Button>
              <Button variant={isDestructive ? "base" : "primary"} isDefault={!isDestructive} isDisabled={isConfirmDisabled} onPress={onConfirm} testID={testID && `${testID}-confirm`}>{confirmLabel}</Button>
            </Actions>
          </ControlSizeContext.Provider>
        </OnMaterial.Provider>
      </Panel>
    </Scrim>
  );
};
