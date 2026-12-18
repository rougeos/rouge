// A dialog, in the window's overlay layer (components.md, sections 4 and 13; docs/overlays.md).
// It does not move in or out: it is complete in the frame it appears and gone in the frame after
// it closes (D70).
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";
import { Button } from "./button.tsx";
import { useInPreview } from "./preview.tsx";
import { strings } from "./strings.ts";

//
// Props.
//

export interface DialogProps {
  readonly title: string;
  readonly description?: string;
  /** The default button's label (strings.ts: "OK"); Return presses it. */
  readonly confirmLabel?: string;
  /** The cancel button's label (strings.ts: "Cancel"); Escape presses it. */
  readonly cancelLabel?: string;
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

// The scrim over the window, centring the panel.
const Scrim = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
  bg-scrim
`;

// surface-1 (dark: surface-2), a 0.5 pt line-2 edge, radius 20, the dialog shadow; 16 pt sides
// and bottom, 14 pt top.
const Panel = tiwi.view`
  flex
  flex-col
  pt-3.5
  ps-4
  pe-4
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

const Title = tiwi.text`
  text-xl
  font-semibold
  whitespace-normal
`;

const Description = tiwi.text`
  mt-2
  text-sm
  text-secondary
  whitespace-normal
`;

const Body = tiwi.view`
  flex
  flex-col
  gap-2
  mt-3
`;

const Actions = tiwi.view`
  flex
  flex-row
  justify-end
  gap-2
  mt-4
`;

//
// Component.
//

/** A modal question: the window behind is dimmed and inert until it is answered. Render it while
 *  open. Focus goes to its first control and stays inside; Return presses the default button,
 *  Escape the cancel button; focus goes back to where it was when it closes. In a preview it
 *  draws in place, over its container, and is not modal. */
export const Dialog: FC<DialogProps> = props => {
  const {
    title, description, confirmLabel = strings.ok, cancelLabel = strings.cancel, isConfirmDisabled, isDestructive, isWide, testID,
    children, onConfirm, onCancel,
  } = props;
  const isPreview = useInPreview();
  return (
    <Scrim overlay={isPreview ? undefined : { modal: true, outside: false }} onDismiss={onCancel} testID={testID && `${testID}-scrim`}>
      <Panel $width={isWide ? "wide" : "regular"} role="dialog" aria-label={title} testID={testID}>
        <Title>{title}</Title>
        {description ? <Description>{description}</Description> : undefined}
        {children ? <Body>{children}</Body> : undefined}
        <Actions>
          <Button size="large" isCancel isDefault={isDestructive} onPress={onCancel} testID={testID && `${testID}-cancel`}>{cancelLabel}</Button>
          <Button size="large" variant={isDestructive ? "base" : "primary"} isDefault={!isDestructive} isDisabled={isConfirmDisabled} onPress={onConfirm} testID={testID && `${testID}-confirm`}>{confirmLabel}</Button>
        </Actions>
      </Panel>
    </Scrim>
  );
};
