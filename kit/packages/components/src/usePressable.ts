// What every pressable control shares: its props, what a parent may give it through
// PressableContext, and the hook that makes its element's props (role, name, states, activation,
// focus). Button, IconButton, the toggles, Select and the menus' triggers.
//
// A click can be over before a frame is drawn. A button, an icon button and a Pressable are
// therefore drawn pressed for a moment at least (`hasPressHold`); what shows its click another
// way (a switch, a segment, an open menu's trigger of its own) is not.
//
// A parent that needs its pressable child to carry something (a menu: the press that opens it,
// whether it is open, the kind of popup, the key it places the popup by) provides it around that
// child. The first pressable control below takes it and provides nothing to its own children, so
// it reaches that one control only (the owner, 2026-12-21, T161; docs/component-style.md).
import type { TrackEvent } from "@rouge-kit/react";
import { createContext, useContext, useLayoutEffect, useRef } from "react";
import { useForced, type ForcedState } from "./preview.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Types.
//

/** What every pressable control takes. */
export interface PressableControlProps {
  /** Takes no input, is skipped by Tab, and fades. */
  readonly isDisabled?: boolean;
  /** The window's default action: Return runs it whatever has focus (a field with a submit
   *  handler excepted). A default button takes the primary look unless given a variant. Never
   *  the default: a destructive action. */
  readonly isDefault?: boolean;
  /** The window's cancel action: Escape runs it, unless a popup or the focused field uses Escape. */
  readonly isCancel?: boolean;
  /** A press destroys something that does not come back (delete, force quit): the click that
   *  brings its window forward does not run it (D213). Its look is its own. */
  readonly isDestructive?: boolean;
  /** A popup this control opens is open: it looks pressed and reports expanded. */
  readonly isOpen?: boolean;
  /** The kind of popup this control opens. */
  readonly popup?: "menu" | "listbox" | "dialog";
  /** A command's shortcut, shown in its tooltip (tranche 2) and reported to assistive technology. */
  readonly shortcut?: string;
  /** Previews only: paint as pressed, keyboard focused or open (see preview.tsx). */
  readonly forceState?: readonly ForcedState[];
  readonly testID?: string;
  /** Runs on release inside and on Space while focused (Return is the default button's, Escape the cancel button's). */
  readonly onPress?: () => void;
  /** The pointer pressed on the control, followed until it is released (a menu's trigger opens
   *  its menu on the press and follows the held pointer into it: menu-hold.ts). */
  readonly onTrack?: (e: TrackEvent) => void;
}

/** What `usePressable` reads: a control's pressable props, its accessible name and description,
 *  whether it is a toggle that is on, and its role. */
export interface PressableInput extends PressableControlProps {
  /** A click shorter than a moment is still drawn pressed for one (PRESS_HOLD_S): for a control
   *  that shows its click no other way. Not a switch, say, or a segment. */
  readonly hasPressHold?: boolean;
  readonly label?: Text;
  readonly description?: Text;
  readonly isPressed?: boolean;
  readonly role?: "button" | "switch" | "checkbox" | "radio" | "tab" | "link";
}

/** What a parent gives the pressable control below it: the relationship between the two (a
 *  popup it opens, whether that is open), a press and a held pointer to follow, a key, and
 *  whether it may be pressed at all. Never its name, its role or its look. */
export interface PressableInjection {
  /** The parent's popup is open: the control looks open and reports expanded. */
  readonly isOpen?: boolean;
  /** The kind of popup the parent opens from the control. */
  readonly popup?: "menu" | "listbox" | "dialog";
  /** The control's key, which the parent places its popup by. */
  readonly testID?: string;
  /** The keys act on the control, though its surface never has the keyboard (the locked screen): it has
   *  the ring, and a screen reader follows it. */
  readonly hasKeys?: boolean;
  /** The parent can not be used now: the control takes no input. */
  readonly isDisabled?: boolean;
  /** Runs after the control's own. */
  readonly onPress?: () => void;
  /** Runs after the control's own. */
  readonly onTrack?: (e: TrackEvent) => void;
}

/** The props of a pressable control's own element. */
export interface PressableHost {
  readonly role: NonNullable<PressableInput["role"]>;
  readonly "aria-label": Text | undefined;
  readonly "aria-description": Text | undefined;
  readonly "aria-pressed": boolean | undefined;
  readonly "aria-expanded": boolean | undefined;
  readonly "aria-haspopup": PressableControlProps["popup"];
  readonly disabled: boolean | undefined;
  readonly focusable: boolean;
  readonly defaultAction: boolean | undefined;
  readonly cancelAction: boolean | undefined;
  readonly isDestructive: boolean | undefined;
  readonly onPress: (() => void) | undefined;
  readonly onTrack: ((e: TrackEvent) => void) | undefined;
  readonly onFocus: (() => void) | undefined;
  readonly onBlur: (() => void) | undefined;
  readonly forceState: ("press" | "focus")[] | undefined;
  readonly readerFocus: boolean | undefined;
  readonly testID: string | undefined;
  readonly pressHold: number | undefined;
}

//
// Constants.
//

/** The shortest time a held press is drawn, from the press on, in seconds (the owner,
 *  2026-12-26, T1592). The renderer draws it, so no frame of React's is between. */
const PRESS_HOLD_S = 0.08;

/** What a parent gives the first pressable control below it. A control provides `undefined` to
 *  its own children, so that nothing inside it takes the same again. */
export const PressableContext = createContext<PressableInjection | undefined>(undefined);

/** Takes the focus from a pressable control that has it and goes, or is disabled: given by what
 *  holds controls that come and go while the person works in it (a table's `emptyContent`). It
 *  reaches every control below. Without it the focus would be nowhere in the window. */
export const FocusReturnContext = createContext<(() => void) | undefined>(undefined);

//
// Hooks.
//

/**
 * The props of a pressable control's own element: its own, with what a parent gave through
 * PressableContext merged in.
 *
 * - The press and the held pointer: the control's own handler runs, then the parent's.
 * - Disabled, by itself or by the parent: neither runs, and it is not focusable.
 * - Open: by itself, by the parent, or forced in a preview.
 * - The popup's kind and the key: the parent's, which describe the relationship, over the
 *   control's own.
 * - The name, the role, pressed, default and cancel: the control's own only.
 *
 * Below a FocusReturnContext it also gives the focus up as that says.
 */
export function usePressable(p: PressableInput): PressableHost {
  const given = useContext(PressableContext);
  const forced = useForced(p.forceState, given?.testID ?? p.testID);
  const isDisabled = !!p.isDisabled || !!given?.isDisabled;
  const isOpen = !!p.isOpen || !!given?.isOpen || forced.open;
  const popup = given?.popup ?? p.popup;
  const onPress = both(p.onPress, given?.onPress);
  const onTrack = both(p.onTrack, given?.onTrack);
  const returnFocus = useContext(FocusReturnContext);
  const hasFocus = useRef(false);
  // As it goes or is disabled, in that commit: the core tells that it lost the focus only later.
  useLayoutEffect(() => () => {
    if (hasFocus.current) {
      hasFocus.current = false;
      returnFocus?.();
    }
  }, [isDisabled, returnFocus]);
  return {
    role: p.role ?? "button",
    "aria-label": p.label,
    "aria-description": p.description,
    "aria-pressed": p.isPressed,
    "aria-expanded": popup || isOpen ? isOpen : undefined,
    "aria-haspopup": popup,
    disabled: given?.isDisabled ? true : p.isDisabled,
    focusable: !isDisabled,
    defaultAction: p.isDefault,
    cancelAction: p.isCancel,
    isDestructive: p.isDestructive,
    onPress: isDisabled ? undefined : onPress,
    onTrack: isDisabled ? undefined : onTrack,
    onFocus: returnFocus && (() => { hasFocus.current = true; }),
    onBlur: returnFocus && (() => { hasFocus.current = false; }),
    forceState: forced.forceState ?? (given?.hasKeys ? ["focus"] : undefined),
    readerFocus: given?.hasKeys,
    testID: given?.testID ?? p.testID,
    pressHold: p.hasPressHold ? PRESS_HOLD_S : undefined,
  };
}

/** One handler that runs `first`, then `then`; either alone when the other is missing. */
function both<A extends unknown[]>(first: ((...a: A) => void) | undefined, then: ((...a: A) => void) | undefined) {
  if (!first || !then) return first ?? then;
  return (...a: A) => { first(...a); then(...a); };
}
