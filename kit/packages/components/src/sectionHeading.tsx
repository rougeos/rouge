// The words of a section's heading, the same in a sidebar and over a table's groups of rows
// (T1960; the owner, 2026-12-31: "let's unify this work with the sidebar heading redesign"). The
// room around them is each control's own. It is part of the sidebar's template row, so it takes
// what it shows as props and uses no state.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { SectionHeadingLook } from "./section-heading.ts";

//
// Props.
//

interface SectionHeadingProps {
  readonly look: SectionHeadingLook;
  /** Whether it stands on the see-through material, where the gray is stronger. */
  readonly isOnMaterial: boolean;
  /** `none` where the box around the words is the heading to a screen reader. */
  readonly role: "heading" | "none";
  readonly children: ReactNode;
}

//
// Style.
//

const Words = tiwi.text`
  grow
  min-w-0
  truncate-fade
  text-xs
  font-semibold
  text-secondary

  ${{
    material: `text-secondary-material`,
  }}

  ${{
    // For the comparison only. After `material`, so that the lighter ink stands on it.
    look: {
      today: "",
      small: `
        text-code-xs
        font-medium
        text-disabled
      `,
      mac: `
        text-code-xs
        font-bold
      `,
      caps: `
        text-code-xs
        tracking-wider
      `,
      room: "",
    },
  }}
`;

//
// Component.
//

export const SectionHeading: FC<SectionHeadingProps> = props => {
  const { look, isOnMaterial, role, children } = props;

  return <Words $material={isOnMaterial} $look={look} role={role}>{children}</Words>;
};
