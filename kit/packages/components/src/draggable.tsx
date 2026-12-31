// The element that anything the user drags starts from (docs/drags.md; D233): a slider's knob, a
// window, a divider.
//
//   const Knob = tiwi(Draggable)`
//     size-4.5
//     rounded-full
//   `;
//   <Knob place={place} handle={track} constraints={[axis("x"), within("parent")]}
//     onDrag={(e) => setPlace(e.placed)} />
//
// The app places it, from the place the constraints gave (`e.placed`). Until that commit comes, the
// interface thread draws it there already, in the frame of each pointer input, so it is never
// behind the pointer; where the app puts it elsewhere, the app's place is the one that stays.
//
// The constraints (`axis`, `step`, `stops`, `within`; @rouge-kit/react) are applied in their order,
// each on the place the one before it gave: where two disagree, the last one wins. Write where it
// may move first, where it likes to rest next, and where it must stay last.
import type {
  AdjustEvent, CompiledStyle, DragConstraint, DragDrives, DragEvent, DragPlace, HostNode, Role,
} from "@rouge-kit/react";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode, Ref, RefObject } from "react";

//
// Props.
//

export interface DraggableProps {
  /** Its accessible name, for one that the keyboard moves too. */
  readonly label?: Text;
  readonly role?: Role;
  /** Where it is in its parent: from the start edge, then from the top; in points, or as a share
   *  of the parent's size. */
  readonly place: DragPlace;
  /** The element whose press drags it: a window's title bar, a slider's track. It drags one
   *  element only. Default: this element. */
  readonly handle?: RefObject<HostNode | null>;
  /** Where the pointer holds it: `where-pressed` (the default), or its `center`, which a press
   *  beside it brings to the pointer. */
  readonly grab?: "where-pressed" | "center";
  /** Where it may go, in order; the last one wins. Default: anywhere. */
  readonly constraints?: readonly DragConstraint[];
  /** A shared value that moves with it, for what must be drawn with it in the same frame. */
  readonly drives?: DragDrives;
  /** Its value, for one that the keyboard and assistive technology move too (`onAdjust`). */
  readonly range?: { readonly v: number; readonly min: number; readonly max: number; readonly step?: number; readonly text?: string };
  /** Takes no input, and is not dragged. */
  readonly isDisabled?: boolean;
  /** Previews only: the states painted. */
  readonly forceState?: ("press" | "focus")[];
  /** Its size, and what else is computed. */
  readonly style?: CompiledStyle;
  readonly testID?: string;
  /** Its look, given by `tiwi(Draggable)`. */
  readonly className?: string;
  readonly ref?: Ref<HostNode>;
  readonly children?: ReactNode;
  /** The press, each move and the release. The app usually takes `e.placed` as its place. */
  readonly onDrag?: (e: DragEvent) => void;
  readonly onAdjust?: (e: AdjustEvent) => void;
}

//
// Style.
//

// No look of its own: the caller's comes in as `className`.
const Frame = tiwi.view``;

//
// Component.
//

/** An element that the user drags, in the look its `tiwi(Draggable)` gives it. */
export const Draggable: FC<DraggableProps> = props => {
  const {
    label, role, place, handle, grab, constraints, drives, range, isDisabled, forceState, style, testID, className, ref, children, onDrag, onAdjust,
  } = props;
  const [x, y] = place;
  return (
    <Frame
      ref={ref}
      className={className}
      style={{ ...style, abs: [x, y] }}
      draggable={isDisabled ? undefined : { handle, grab, constraints, drives }}
      onDrag={onDrag}
      range={range}
      onAdjust={isDisabled ? undefined : onAdjust}
      role={role}
      aria-label={label}
      disabled={isDisabled}
      forceState={forceState}
      testID={testID}
    >
      {children}
    </Frame>
  );
};
