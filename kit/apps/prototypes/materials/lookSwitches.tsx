// The selection switches of T127 (look-choices.ts): how a selected row is drawn in lists and
// tables, and in sidebars.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl } from "@rouge-kit/components";
import { LIST_CHOICES, SIDEBAR_CHOICES, type LooksState } from "./look-choices.ts";

//
// Props.
//

interface LookSwitchesProps {
  readonly looks: LooksState;
  /** Names the two switches `<testID>-list` and `<testID>-sidebar`. */
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const Label = tiwi.text`
  w-16
  shrink-0
  text-xs
  text-secondary
`;

//
// Component.
//

/** The two switches, one over the other. */
export const LookSwitches: FC<LookSwitchesProps> = props => {
  const { looks, testID } = props;
  return (
    <Layout>
      <Line>
        <Label>Selection</Label>
        <SegmentedControl options={LIST_CHOICES} value={looks.list} onChange={looks.setList} label="Selection in lists and tables" size="small" testID={`${testID}-list`} />
      </Line>
      <Line>
        <Label>Sidebar</Label>
        <SegmentedControl options={SIDEBAR_CHOICES} value={looks.sidebar} onChange={looks.setSidebar} label="Selection in sidebars" size="small" testID={`${testID}-sidebar`} />
      </Line>
    </Layout>
  );
};
