// Buttons joined in one shape (components.md, section 3).
//
// Buttons joined in one shape, a short separator between neighbours, as classic macOS toolbars
// grouped Back and Forward (owner, 2026-12-18, T126: "multiple buttons are grouped together with
// small separators between them. Not always, but sometimes we'll use that"). Not a segmented
// control: nothing is selected; each member is a button of its own (a Tab stop, its own press),
// and a member may be a toggle (`isChecked`).
//
// The shape is the standard button's: fill-2 at rest, the control's height and corner. The
// members draw no fill at rest, so a disabled one fades its ink and the shape stays whole (as
// AppKit dims a disabled segment's content only). A member's press fills its own part, the first
// and last taking the shape's outer corners: over the shape's fill-2, fill-3 in light and fill-2
// in dark land on the standalone button's pressed fill-4 (black 15.4% against 15%, white 22.6%
// against 22%); a checked toggle the same, one rung further while pressed. The keyboard's ring is
// drawn inside the member (`ring-inset`), following its part of the shape, so it does not cover a
// neighbour. The separator: 1 pt wide, half the control's height, centred, line-2 over the shape.
// It is not drawn beside a member that is pressed (pointer or Space) or on (a toggle on, its popup
// open), as AppKit hides its dividers beside a selected segment (owner, T157: "hide separators on
// sides of a pressed or activated button (without a gap)"): hidden by ink, its 1 pt column kept,
// so nothing moves. The rule: a column between two members draws the separator when both are at
// rest, nothing when exactly one is active (pressed, on or open), and the active fill, as tall as
// the shape, when both are, so that they read as one with no gap. A member's pressed fill is
// drawn 1 pt wider than its box on each side that has a column (`PressEdge`, on its own press,
// `group-active:`), and a column goes transparent while either neighbour is pressed
// (`adjacent-active:`, at once, no view run), so the pressed fill covers it whatever the
// neighbours' on state: a column that comes after a member in the tree paints above that member's
// edge, hence the transparency. On and open come from the members' props (`isChecked`, `isOpen`).
import { tiwi } from "@rouge-kit/style";
import { Children, Fragment, isValidElement, useContext, type FC, type ReactNode } from "react";
import { ButtonSurfaceContext, isMacosSurface, isRaisedSurface, lightShadeOf } from "./button-surface.ts";
import { JoinedContext } from "./joined-context.ts";
import { useInPreview, type ForcedState } from "./preview.tsx";
import { useControlSize, useMetrics, type ControlSize } from "./scale.ts";
import { useInToolbar } from "./toolbar-context.ts";
import type { Text } from "@rouge-kit/intl";

//
// Constants.
//

/** Whether a member is on, from its props: a toggle on or its popup open (in a preview, forced
 *  open too). */
function isOn(c: ReactNode, isPreview: boolean): boolean {
  if (!isValidElement(c)) return false;
  const p = c.props as { isChecked?: boolean; isOpen?: boolean; forceState?: ForcedState[] };
  return !!p.isChecked || !!p.isOpen || (isPreview && !!p.forceState?.includes("open"));
}

//
// Props.
//

export interface JoinedButtonsProps {
  /** Names the group for assistive technology. */
  readonly label?: Text;
  /** The control scale (scale.ts) for members given none; a toolbar's size in a toolbar. */
  readonly size?: ControlSize;
  readonly testID?: string;
  /** Buttons and icon buttons (or what renders one, a menu's trigger): each becomes a part of the
   *  shape. A member is on when its `isChecked` or `isOpen` prop says so (read here, to hide the
   *  separators beside it), so an element that renders one passes those through. */
  readonly children: ReactNode;
}

//
// Style.
//

const Shape = tiwi.view`
  flex
  flex-row
  items-stretch
  shrink-0
  corner-continuous
  bg-fill-2

  ${{
    // On a material (ButtonSurfaceContext): the solid button's opaque fill under the members,
    // whose own translucent press fills land on the solid button's (fill-3 over white is #e6e6e6).
    solid: `
      bg-white
      dark:bg-[#6a6a6a]
    `,
    raised: "shadow-xs",
    // T185's second round (button-surface.ts): the owner's dark look, A, and light shades with a 3D
    // edge for the opaque chrome; the members' presses darken (light) or brighten (dark) the shape.
    lightFill: {
      shade1: "bg-[#f2f2f2]",
      shade2: "bg-[#ebebeb]",
      shade3: "bg-[#e3e3e3]",
      none: "",
    },
    lightEdge: "shadow-[inset_0_0.5px_0_rgb(255_255_255/0.9),0_0.5px_1px_rgb(0_0_0/0.25)]",
    darkFill: "dark:bg-white/25",
    darkEdge: "dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.15),0_0.5px_1px_rgb(0_0_0/0.25)]",
    $defaultVariants: { lightFill: "none" },
  }}
`;

const Joint = tiwi.view`
  w-px
  shrink-0
  self-center
  bg-line-2
  adjacent-active:bg-transparent

  ${{
    beside: {
      none: "",
      one: "bg-transparent",
      both: `
        bg-fill-3
        dark:bg-fill-2
        adjacent-active:bg-transparent
      `,
    },
    $defaultVariants: { beside: "none" },
  }}
`;

//
// Component.
//

/** Buttons joined in one shape with a short separator between neighbours (a toolbar's Back and
 *  Forward). Each is its own button and Tab stop; none is selected. */
export const JoinedButtons: FC<JoinedButtonsProps> = props => {
  const { label, size: sizeGiven, testID, children } = props;
  const size = useControlSize(sizeGiven);
  const m = useMetrics(size);
  const isDim = useInToolbar();
  const surface = useContext(ButtonSurfaceContext);
  const items = Children.toArray(children);
  const n = items.length;
  const isPreview = useInPreview();
  const on = items.map((c) => isOn(c, isPreview));
  // The column before member i, by how many of its neighbours are on; between two that are on it
  // is as tall as the shape, in their fill.
  const beside = (i: number) => (on[i - 1] && on[i] ? "both" : on[i - 1] || on[i] ? "one" : "none");
  return (
    <Shape
      role="group"
      aria-label={label}
      $solid={surface !== "today"}
      $raised={isRaisedSurface(surface)}
      $lightFill={lightShadeOf(surface)}
      $lightEdge={lightShadeOf(surface) !== "none"}
      $darkFill={isMacosSurface(surface)}
      $darkEdge={isMacosSurface(surface)}
      style={{ h: m.height, radius: m.radius }}
      testID={testID}
    >
      {items.map((c, i) => (
        <Fragment key={i}>
          {i > 0 ? <Joint role="none" $beside={beside(i)} style={{ h: beside(i) === "both" ? m.height : Math.round(m.height / 2) }} testID={testID && `${testID}-sep-${i}`} /> : undefined}
          <JoinedContext.Provider value={{ at: n === 1 ? "only" : i === 0 ? "first" : i === n - 1 ? "last" : "middle", size, isDim }}>{c}</JoinedContext.Provider>
        </Fragment>
      ))}
    </Shape>
  );
};
