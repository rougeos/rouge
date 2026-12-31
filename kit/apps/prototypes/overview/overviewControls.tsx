// The switches of the overview's prototype (T801), above the screen, so that they cover nothing of what
// is judged: open or close it, the layout, how many windows, and how many of them the last change moved.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { SETS } from "./overview-windows.ts";
import type { LayoutId } from "./overviewLayout.ts";
import type { Overview } from "./useOverview.ts";

//
// Constants.
//

const LAYOUTS: { value: LayoutId; label: Text }[] = [
  { value: "places", label: t`A, Places` },
  { value: "columns", label: t`B, Columns` },
  { value: "anew", label: t`Laid Out Anew, as on a Mac` },
];

//
// Props.
//

interface OverviewControlsProps {
  readonly overview: Overview;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
`;

const Switches = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

// Two lines whatever they say, so that the screen under them never moves by itself.
const Lines = tiwi(Column)`
  gap-1
`;

const Hint = tiwi.text`
  text-xs
  text-secondary
`;

const Moved = tiwi.text`
  text-xs
  font-semibold
  text-primary
  tabular-nums
`;

//
// Component.
//

export const OverviewControls: FC<OverviewControlsProps> = props => {
  const { overview } = props;
  const { layout, set, isOpen, change } = overview;
  return (
    <Layout>
      <Switches>
        <Button variant="primary" size="small" testID="overview-toggle" onPress={() => overview.onOpenChange(!isOpen)}>{isOpen ? t`Hide Overview` : t`Show Overview`}</Button>
        <SegmentedControl label={t`Layout`} options={LAYOUTS} value={layout} size="small" testID="overview-choose-layout" onChange={overview.onLayout} />
        <SegmentedControl label={t`Windows`} options={SETS} value={set} size="small" testID="overview-choose-set" onChange={overview.onSet} />
      </Switches>
      <Lines>
        <Hint>{t`O shows and hides it. Press a window to go to it, an app in the dock for one more window, a red button to close one.`}</Hint>
        <Moved testID="overview-moved">{change ? t`Windows that moved: ${change.moved} of ${change.others}` : t`Windows that moved: nothing changed yet`}</Moved>
      </Lines>
    </Layout>
  );
};
