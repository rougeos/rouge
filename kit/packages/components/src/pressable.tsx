// An element that presses, in a look of its own: what an app starts from when the element it
// needs is none of the library's controls (a menu bar's title in the shell's look, a tile on the
// lock screen, a notification's body). It takes what a parent gives through PressableContext, as
// every library control does (usePressable.ts; D212), so it can be a menu's trigger or a menu
// bar's title as it is.
//
//   const DockTile = tiwi(Pressable)`
//     size-12
//     rounded-xl
//     active:bg-fill-3
//   `;
//   <DockTile label="Files" onPress={open} />
//
// usePressable stays for an element that cannot be a Pressable: one that is not a view (Link, a
// run of text).
import type { CompiledStyle, HostNode, KeyDownEvent, TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode, Ref } from "react";
import type { ForcedState } from "./preview.tsx";
import { PressableContext, usePressable } from "./usePressable.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface PressableProps {
  /** Its accessible name. */
  readonly label: Text;
  /** A longer text that assistive technology offers after the name. */
  readonly description?: Text;
  /** Its role, where it is not a button. */
  readonly role?: "button" | "tab";
  /** Takes no input and is skipped by Tab. */
  readonly isDisabled?: boolean;
  /** A press destroys something: the click that brings its window forward does not run it. */
  readonly isDestructive?: boolean;
  /** A short click is still drawn pressed for a moment (default); `false` for one that shows
   *  its click another way. */
  readonly hasPressHold?: boolean;
  /** A popup it opens is open: it reports expanded and draws its `open:` classes. */
  readonly isOpen?: boolean;
  /** The kind of popup it opens. */
  readonly popup?: "menu" | "listbox" | "dialog";
  /** A toggle that is on: it reports pressed. No style state follows it (there is no `pressed:`
   *  variant): its look comes from a `$` variant of its own. */
  readonly isPressed?: boolean;
  /** Chosen among the elements beside it (a tile, a task in a list of them). */
  readonly isSelected?: boolean;
  /** Reached by Tab and by the arrows of its group (default); `false` for one that the keyboard
   *  reaches another way. */
  readonly isFocusable?: boolean;
  /** The keys it takes while focused, beside Space (onKeyDown). */
  readonly keys?: string[];
  /** Its size where it is computed. */
  readonly style?: CompiledStyle;
  /** Previews only: paint as pressed or keyboard focused (see preview.tsx). */
  readonly forceState?: readonly ForcedState[];
  readonly testID?: string;
  /** Its look, given by `tiwi(Pressable)`. */
  readonly className?: string;
  readonly ref?: Ref<HostNode>;
  readonly children?: ReactNode;
  /** Runs on release inside, and on Space while focused. */
  readonly onPress?: () => void;
  /** The pointer pressed on it, followed until it is released. */
  readonly onTrack?: (e: TrackEvent) => void;
  readonly onKeyDown?: (e: KeyDownEvent) => void;
}

//
// Style.
//

// No look of its own: the caller's comes in as `className`.
const Frame = tiwi.view``;

//
// Component.
//

/** An element that presses, in the look its `tiwi(Pressable)` gives it. */
export const Pressable: FC<PressableProps> = props => {
  const {
    label, description, role, isDisabled, isOpen, popup, isPressed, isSelected, isFocusable = true, keys, style, forceState, testID, className, ref, children, onPress,
    onTrack, onKeyDown, hasPressHold = true, isDestructive,
  } = props;
  const host = usePressable({ label, role, isDisabled, isOpen, popup, isPressed, isDestructive, forceState, testID, onPress, onTrack, hasPressHold });
  return (
    <Frame ref={ref} className={className} style={style} {...host} focusable={isFocusable && host.focusable} aria-description={description} aria-selected={isSelected} keys={keys} onKeyDown={onKeyDown}>
      <PressableContext.Provider value={undefined}>{children}</PressableContext.Provider>
    </Frame>
  );
};
