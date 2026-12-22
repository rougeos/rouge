// A toolbar's run of controls (components.md, section 3).
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";
import { Row } from "./row.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface ToolbarGroupProps {
  /** Names the group for assistive technology. */
  readonly label?: Text;
  readonly children: ReactNode;
}

//
// Style.
//

// 4 px apart; never shrinks.
const Group = tiwi(Row)`
  items-center
  gap-1
  shrink-0
`;

//
// Component.
//

/** A toolbar's run of controls: 4 px apart, never shrinks. */
export const ToolbarGroup: FC<ToolbarGroupProps> = props => {
  const { label, children } = props;
  return (
    <Group role="toolbar" aria-label={label}>
      {children}
    </Group>
  );
};
