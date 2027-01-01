// A dialog, in the window's overlay layer (components.md, sections 4 and 13; docs/overlays.md).
// It does not move in or out: it is complete in the frame it appears and gone in the frame after
// it closes (D70).
//
// While it is open it takes the window's commands (T3058; docs/commands.md, "A dialog"): it is a
// modal scope of its own, so an app turns nothing off by hand.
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
// A dialog that comes by itself (`isUnasked`: a device asks to pair) may come while the person types or
// clicks. Its buttons, Return and Escape take a press only once it has been in sight for the moment the
// desktop's own questions wait (inSight.ts), counted from its first frame on the screen: a button or a
// key that went down before then does nothing, whenever it comes up. Escape is held to it as the others
// are, as on the desktop's card for an app's first start. With `hasNoDefaultButton` no button is Return's:
// the focus rests on the buttons' row, which presses nothing, until the person moves it.
//
// It opens at its first line, unless a field in it asks for the focus: that one is in view. If the
// control that would get the focus is further down (below a long text, or the chosen option of many),
// it does not get it, since Space would press what nobody sees. The scrolling part has it: Space and
// the paging keys scroll, and Tab goes to the control and brings it into view.
//
// Which button is the main one (the owner, 2027-01-01, T3097: Cancel is none). The default button,
// drawn primary, is the one that does what the dialog is about. Where pressing it loses something, the
// caller says so with `loss`:
//   - "chosen": the person asked for it by name ("Empty the Trash", "Force Quit") and the dialog only
//     confirms it. The button stays the default, as the Mac's guidelines say, and does not turn red.
//   - "warned": they did not ask for the loss (a save that would replace a file, an app closed to be
//     updated). No button is the default, Return does nothing, and the button is red.
// With either, the button's first press in a window behind only brings the window forward (D213).
// Cancel is never the default and never drawn as the main button; Escape presses it.
//
// A dialog may offer a second choice beside its default (T1664): at the left end of the row,
// Cancel and the default together at the right. In a row too narrow for that the second choice has
// a line of its own above them; the layout decides it in the first frame. The focus at the opening
// stays where it is without it, so that Space does not take the second choice unasked.
// Cancel and the default stay together, on a line of their own when the three do not fit, and stack
// only when the two alone do not fit.
//
// The buttons are outside that part, so their row passes it Up and Down. The paging keys, Home and
// End reach it by themselves: the renderer gives one that nothing took to the first area in the
// dialog that scrolls, and to none behind it.
import { native, notifyOnNextCommit, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { CommandPlaceContext, CommandScope } from "@rouge-kit/commands";
import { tiwi } from "@rouge-kit/style";
import { Children, useCallback, useContext, useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { Button } from "./button.tsx";
import { OnMaterial } from "./material-context.ts";
import { useInPreview } from "./preview.tsx";
import { ControlSizeContext, DIALOG_SIZE } from "./scale.ts";
import { FocusReturnContext } from "./usePressable.ts";
import { t, type Text } from "@rouge-kit/intl";
import { inputBegan } from "@rouge-kit/react/platform";
import { countsFrom, IN_SIGHT } from "./inSight.ts";

//
// Constants.
//

const LINE_KEYS = ["ArrowUp", "ArrowDown"];

// How far an arrow goes, as in an area that has the focus itself.
const LINE = 40;

// How much of a control in view is enough for it to have the focus: a large one's height, or all of
// a smaller one, less what the display's pixels may round.
const CONTROL = 28;
const ROUNDING = 1;

//
// Props.
//

/** A second choice beside the default. It has no key of its own, and is never the default. */
export interface DialogAlternate {
  readonly label: Text;
  readonly isDisabled?: boolean;
  readonly onPress: () => void;
}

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
  /** What pressing the main button loses, and whether the person asked for that by name (see above).
   *  Absent: nothing is lost. "warned" leaves the dialog without a default button, as
   *  `hasNoDefaultButton` does. */
  readonly loss?: "chosen" | "warned";
  /** The size of every control in the dialog that is given none, its own buttons included. Large unless given (T286). */
  readonly size?: "regular" | "large";
  readonly isWide?: boolean;
  /** The focus starts at the last row's buttons and not at the first control between them and the
   *  title: where Space must not press that one, for somebody who types on as the dialog comes up.
   *  One of those that has the focus and goes, or is disabled, gives it to the buttons too. */
  readonly shouldFocusButtons?: boolean;
  /** No button is the default: none looks it or is told as it, and Return does nothing. Escape still
   *  cancels. Where the focus would be on a button as the dialog opens, it rests on their row. */
  readonly hasNoDefaultButton?: boolean;
  /** It comes by itself, not from what the person just did: its buttons, Return and Escape take a press
   *  only once it has been in sight for half a second. A press or a key that was down before then does
   *  nothing. What is between the title and the buttons is not held back. */
  readonly isUnasked?: boolean;
  /** It is alone in a shell surface not much larger than itself: what is behind is not dimmed here,
   *  and there is room for its shadow on every side. */
  readonly hasOwnSurface?: boolean;
  /** At the left end of the buttons; on a line of its own above them when the row is too narrow. */
  readonly alternate?: DialogAlternate;
  readonly testID?: string;
  readonly children?: ReactNode;
  readonly onConfirm: () => void;
  /** Without it there is one button, which Return and Escape both press. */
  readonly onCancel?: () => void;
}

//
// Style.
//

// The scrim over the window, centring the panel; its padding is the room the panel leaves above and
// below. In a surface of the dialog's own it ends where the room of the panel's shadow begins
// (--shadow-dialog: 24 down, blurred by 80).
const Scrim = tiwi.view`
  absolute
  start-0
  end-0
  flex
  items-center
  justify-center

  ${{
    ground: {
      window: `
        inset-y-0
        py-4
        bg-scrim
      `,
      surface: `
        top-14
        bottom-26
      `,
    },
  }}
`;

// surface-1 (dark: surface-2), a 0.5 pt line-2 edge, radius 20, the dialog shadow; a dialog's edge
// (20 pt, T454) on every side. The sides are its parts' own: the middle runs to the panel's edges.
const Panel = tiwi.view`
  flex
  flex-col
  max-h-full
  py-dialog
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
  mx-dialog
  text-xl
  font-semibold
  truncate-fade
`;

// The gaps round a description on its line of 19 (T1612): 10 under the title, 12 to what follows,
// a dialog's edge (20) above the buttons. With no description the body is 12 under the title.
//
// What is between the title and the buttons. At rest at an end it has no fade there, so a dialog
// that fits is drawn with none.
const Middle = tiwi.scroll`
  flex
  flex-col
  shrink
  gap-fields
  px-dialog
  pb-dialog
  focus-visible:ring-2
  ring-focus-ring
  ring-inset
  scroll-fade
  scroll-fade-min-0

  ${{
    first: {
      description: "pt-2.5",
      body: "pt-3",
    },
  }}
`;

const Description = tiwi.text`
  shrink-0
  text-xs
  leading-[19px]
  text-secondary
  text-balance
  whitespace-normal
`;

const Body = tiwi.view`
  flex
  flex-col
  shrink-0
  gap-fields
`;

// The second choice, then the pair: each at its own size, the pair taking the rest of the line, or
// of the next one. With no default button the focus rests on the row: it presses nothing, so it has
// no ring.
const Actions = tiwi.view`
  flex
  flex-row
  justify-end
  flex-wrap
  shrink-0
  gap-controls
  mx-dialog
  outline-none

  ${{
    spaced: "mt-dialog",
    // The second choice alone on its line stands at the left.
    second: "justify-start",
  }}
`;

// The second choice's own box: never wider than the row, so that a longer label is cut.
const Second = tiwi.view`
  flex
  flex-col
  min-w-0
  max-w-full
`;

// Cancel and the default, kept together and at the right. `flex-auto`, not `grow`: the pair's own
// width decides which line it takes.
const Pair = tiwi.view`
  flex
  flex-row
  flex-wrap
  justify-end
  flex-auto
  gap-controls
`;

//
// Component.
//

/** A modal question: the window behind is dimmed and inert until it is answered. Render it while
 *  open. Its controls are large unless given a size; its title is one line. In a window too low
 *  for it, what is between the title and the buttons scrolls. Focus goes to its
 *  first control and stays inside; Return presses the default button, Escape the cancel button;
 *  focus goes back to where it was when it closes. `hasNoDefaultButton` and `isUnasked` are for a
 *  question that comes by itself. In a `CommandWindow`, only commands handled inside it run while it
 *  is open, and Quit, Hide, Minimize and Zoom. In a preview it draws in place, over its
 *  container, and is not modal. */
export const Dialog: FC<DialogProps> = props => {
  const {
    title, description, confirmLabel = t`OK`, cancelLabel = t`Cancel`, isConfirmDisabled, loss, size, isWide, shouldFocusButtons, hasNoDefaultButton, isUnasked, hasOwnSurface, alternate, testID,
    children, onConfirm, onCancel,
  } = props;
  const isPreview = useInPreview();
  // With the other answer to whether a warning highlights its button (T2938), false.
  const isWarning = loss === "warned";
  const isUndefaulted = hasNoDefaultButton || isWarning;
  // A window with no commands has none to take.
  const hasCommands = !!useContext(CommandPlaceContext);
  const hasMiddle = !!description || !!children;
  const middle = useRef<HostNode>(null);
  const pair = useRef<HostNode>(null);
  const actions = useRef<HostNode>(null);
  const [isReading, setIsReading] = useState(false);
  // With no default button the row of the buttons takes the focus, and gives up being a Tab stop as
  // the focus leaves it.
  const [isResting, setIsResting] = useState(!!isUndefaulted && !isPreview);
  const isSentBack = useRef(false);
  /** When the first frame with the dialog was on the screen. */
  const shownAt = useRef<number>(undefined);
  // A modal gives the focus to its first control, which is then the second choice. With no
  // children there is nothing else it could be, so Cancel has it from the first frame. A preview is
  // not modal and takes no focus.
  const isSecondFirst = !!alternate && !isPreview;
  // Conditional children that are all absent are still an array of them.
  const hasChildren = Children.toArray(children).length > 0;
  useLayoutEffect(() => {
    if ((shouldFocusButtons && !isPreview) || (isSecondFirst && !hasChildren)) toButtons();
  }, []);
  // Asked of the first frame, once it is on screen: the places are known from then on.
  useLayoutEffect(() => {
    void notifyOnNextCommit().then(async () => {
      shownAt.current = Date.now();
      const focus = middle.current ? await native.focusPlace(middle.current) : undefined;
      if (focus && focus.visible[3] < Math.min(focus.rect[3], CONTROL) - ROUNDING) setIsReading(true);
      // Children that take no focus: the second choice has it, and Cancel takes it now.
      if (!focus && isSecondFirst && hasChildren) toButtons();
    });
  }, []);
  useLayoutEffect(() => {
    if (isReading && middle.current) native.focus(middle.current);
  }, [isReading]);
  const toButtons = useCallback(() => {
    if (!isUndefaulted) {
      if (pair.current) void native.focusFirst(pair.current);
    } else if (isResting) {
      if (actions.current) native.focus(actions.current);
    } else {
      // The row is a Tab stop again only once it is drawn so.
      isSentBack.current = true;
      setIsResting(true);
    }
  }, [isUndefaulted, isResting]);
  useLayoutEffect(() => {
    if (isResting && isSentBack.current && actions.current) native.focus(actions.current);
    isSentBack.current = false;
  }, [isResting]);
  // What a press on a button, Return or Escape runs. Assistive technology's press has no time of its
  // own: it counts as it arrives.
  const counted = (press: () => void) => () => {
    const from = shownAt.current === undefined ? undefined : shownAt.current + IN_SIGHT;
    if (!isUnasked || isPreview || countsFrom(inputBegan() ?? { at: Date.now(), isRepeat: false }, from)) press();
  };
  const body = shouldFocusButtons ? <FocusReturnContext.Provider value={toButtons}>{children}</FocusReturnContext.Provider> : children;
  const scrollLine = (e: KeyDownEvent) => {
    const offset = middle.current ? native.scroll(middle.current) : null;
    if (middle.current && offset) native.scrollTo(middle.current, 0, offset[1] + (e.key === "ArrowUp" ? -LINE : LINE));
  };
  const scrim = (
    <Scrim $ground={hasOwnSurface ? "surface" : "window"} overlay={isPreview ? undefined : { modal: true, outside: false }} onDismiss={onCancel ? counted(onCancel) : isConfirmDisabled ? undefined : counted(onConfirm)} testID={testID && `${testID}-scrim`}>
      <Panel $width={isWide ? "wide" : "regular"} role="dialog" aria-label={title} aria-description={description} testID={testID}>
        {/* Opaque: a dialog put up from a control on the material is not on it (material-context.ts). */}
        <OnMaterial.Provider value={false}>
          <ControlSizeContext.Provider value={size ?? DIALOG_SIZE}>
            <Title>{title}</Title>
            {/* onScroll: without it native.scroll has no answer for it. */}
            {hasMiddle ? (
              <Middle
                ref={middle}
                $first={description ? "description" : "body"}
                focusable={isReading}
                onScroll={() => {}}
                testID={testID && `${testID}-middle`}
              >
                {description ? <Description>{description}</Description> : undefined}
                {children ? <Body>{body}</Body> : undefined}
              </Middle>
            ) : undefined}
            <Actions ref={actions} $spaced={!hasMiddle} $second={!!alternate} focusable={isResting} onBlur={() => setIsResting(false)} keys={LINE_KEYS} onKeyDown={scrollLine} testID={testID && `${testID}-actions`}>
              {alternate ? (
                <Second>
                  <Button isDisabled={alternate.isDisabled} onPress={counted(alternate.onPress)} testID={testID && `${testID}-alternate`}>{alternate.label}</Button>
                </Second>
              ) : undefined}
              <Pair ref={pair}>
                {onCancel ? <Button isCancel onPress={counted(onCancel)} testID={testID && `${testID}-cancel`}>{cancelLabel}</Button> : undefined}
                <Button variant={isWarning ? "danger" : isUndefaulted ? "base" : "primary"} isDestructive={!!loss} isDefault={!isUndefaulted} isDisabled={isConfirmDisabled} onPress={counted(onConfirm)} testID={testID && `${testID}-confirm`}>{confirmLabel}</Button>
              </Pair>
            </Actions>
          </ControlSizeContext.Provider>
        </OnMaterial.Provider>
      </Panel>
    </Scrim>
  );
  return hasCommands && !isPreview ? <CommandScope name="dialog" isModal>{scrim}</CommandScope> : scrim;
};
