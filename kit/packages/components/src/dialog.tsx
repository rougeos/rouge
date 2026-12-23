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
//
// It opens at its first line, unless a field in it asks for the focus: that one is in view. If the
// description leaves no room for the first control, that control does not get the focus, since Space
// would press what nobody sees. The scrolling part has it: Space and the paging keys scroll, and Tab
// goes to the control and brings it into view.
//
// The buttons are outside that part, so their row passes it the keys that scroll. Without that, a
// dialog that is only a long text could not be read with the keyboard, and Page Down would move a
// list behind the dialog: the renderer gives a paging key that nothing took to the first area in the
// window that scrolls.
import { native, notifyOnNextCommit, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { Button } from "./button.tsx";
import { OnMaterial } from "./material-context.ts";
import { useInPreview } from "./preview.tsx";
import { ControlSizeContext, DIALOG_SIZE } from "./scale.ts";
import { t, type Text } from "@rouge-kit/intl";

//
// Constants.
//

// Space is not one of them: it presses the button that has the focus.
const SCROLL_KEYS = ["ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"];

// How far an arrow and a Page key go, as the renderer's own: 40 pt, and 90% of the height.
const LINE = 40;
const PAGE = 0.9;

// From the description's end to the end of a control right below it: the gap, and a large control.
const FIRST_CONTROL = 12 + 28;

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
  /** With a long text of the app's own among them, give `shouldAutoFocus` to the control that is to
   *  have the focus: the dialog leaves its first control only for a long `description`. */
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
  focus-visible:ring-2
  ring-focus-ring
  ring-inset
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
  const middle = useRef<HostNode>(null);
  const text = useRef<HostNode>(null);
  const isFocusInMiddle = useRef(false);
  const [isReading, setIsReading] = useState(false);
  // Read from the first frame, once it is on screen: the places are known from then on.
  useLayoutEffect(() => {
    void notifyOnNextCommit().then(() => {
      const area = middle.current ? native.rect(middle.current) : null;
      const read = text.current ? native.rect(text.current) : null;
      if (isFocusInMiddle.current && area && read && read[1] + read[3] + FIRST_CONTROL > area[1] + area[3]) setIsReading(true);
    });
  }, []);
  useLayoutEffect(() => {
    if (isReading && middle.current) native.focus(middle.current);
  }, [isReading]);
  const scrollMiddle = (e: KeyDownEvent) => {
    const node = middle.current;
    if (!node) return;
    if (e.key === "Home") return native.show(node, "start");
    if (e.key === "End") return native.show(node, "end");
    const offset = native.scroll(node);
    const bounds = native.rect(node);
    if (!offset || !bounds) return;
    const by = e.key.startsWith("Page") ? bounds[3] * PAGE : LINE;
    native.scrollTo(node, 0, offset[1] + (e.key.endsWith("Up") ? -by : by));
  };
  return (
    <Scrim overlay={isPreview ? undefined : { modal: true, outside: false }} onDismiss={onCancel} testID={testID && `${testID}-scrim`}>
      <Panel $width={isWide ? "wide" : "regular"} role="dialog" aria-label={title} testID={testID}>
        {/* Opaque: a dialog put up from a control on the material is not on it (material-context.ts). */}
        <OnMaterial.Provider value={false}>
          <ControlSizeContext.Provider value={DIALOG_SIZE}>
            <Title>{title}</Title>
            {/* onScroll, measure: without them native.scroll and native.rect have no answer for it. */}
            {hasMiddle ? (
              <Middle
                ref={middle}
                $first={description ? "description" : "body"}
                measure
                focusable={isReading}
                onScroll={() => {}}
                onFocusWithin={isWithin => { isFocusInMiddle.current = isWithin; }}
                testID={testID && `${testID}-middle`}
              >
                {description ? <Description ref={text} measure>{description}</Description> : undefined}
                {children ? <Body>{children}</Body> : undefined}
              </Middle>
            ) : undefined}
            <Actions $spaced={!hasMiddle} keys={SCROLL_KEYS} onKeyDown={scrollMiddle}>
              <Button isCancel isDefault={isDestructive} onPress={onCancel} testID={testID && `${testID}-cancel`}>{cancelLabel}</Button>
              <Button variant={isDestructive ? "base" : "primary"} isDefault={!isDestructive} isDisabled={isConfirmDisabled} onPress={onConfirm} testID={testID && `${testID}-confirm`}>{confirmLabel}</Button>
            </Actions>
          </ControlSizeContext.Provider>
        </OnMaterial.Provider>
      </Panel>
    </Scrim>
  );
};
