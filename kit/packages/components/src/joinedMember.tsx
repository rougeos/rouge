// A button or icon button drawn as a member of JoinedButtons (joinedButtons.tsx has the shape and
// its separators): it draws no fill at rest, its press fills its own part, and its pressed fill
// covers the columns beside it.
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";
import type { JoinedAt } from "./joined-context.ts";
import { useOnMaterial } from "./material-context.ts";
import type { PressableHost } from "./usePressable.ts";

//
// Props.
//

export interface JoinedMemberProps {
  readonly at: JoinedAt;
  /** In a toolbar: the ink dims in an inactive window. */
  readonly isDim: boolean;
  /** A toggle that is on: one rung up. */
  readonly isSelected?: boolean;
  /** Its size and corners. */
  readonly style: Record<string, unknown>;
  /** Its element's props, from the button's usePressable (usePressable.ts). */
  readonly host: PressableHost;
  readonly children: ReactNode;
}

//
// Style.
//

const Member = tiwi.view`
  group
  flex
  flex-row
  items-center
  justify-center
  shrink-0
  corner-continuous
  text-primary
  active:bg-fill-3
  dark:active:bg-fill-2
  open:bg-fill-3
  dark:open:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
  ring-inset
  disabled:opacity-disabled

  ${{
    selected: `
      text-primary
      bg-fill-3
      dark:bg-fill-2
      active:bg-fill-4
      dark:active:bg-fill-3
    `,
    dim: {
      chrome: "inactive:text-secondary",
      material: "inactive:text-secondary-material",
    },
  }}
`;

/** A member's pressed fill over the column beside it: 1 pt outside its box, at its start or its
 *  end, as tall as the shape, shown only while the member is pressed. */
const PressEdge = tiwi.view`
  absolute
  top-0
  bottom-0
  w-px
  group-active:bg-fill-3
  dark:group-active:bg-fill-2

  ${{
    side: {
      start: "-start-px",
      end: "-end-px",
    },
    selected: `
      group-active:bg-fill-4
      dark:group-active:bg-fill-3
    `,
    $defaultVariants: { side: "start" },
  }}
`;

//
// Component.
//

/** A member of JoinedButtons: its part of the shape, and the pressed fill's edges over the
 *  columns beside it (none at the shape's ends). */
export const JoinedMember: FC<JoinedMemberProps> = props => {
  const { at, isDim, isSelected, style, host, children } = props;
  const isOnMaterial = useOnMaterial();
  return (
    <Member $dim={!isDim ? undefined : isOnMaterial ? "material" : "chrome"} $selected={isSelected} style={style} {...host}>
      {at === "middle" || at === "last" ? <PressEdge role="none" $side="start" $selected={isSelected} /> : undefined}
      {at === "middle" || at === "first" ? <PressEdge role="none" $side="end" $selected={isSelected} /> : undefined}
      {children}
    </Member>
  );
};
