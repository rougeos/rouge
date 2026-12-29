// The switches of the overview's prototype (T801), above the screen, so that they cover nothing of what
// is judged; at their end, how many windows the last change moved.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { plural, t, type Text } from "@rouge-kit/intl";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { SETS } from "./overview-windows.ts";
import type { LayoutId } from "./overviewLayout.ts";
import type { Overview, PressDoes } from "./useOverview.ts";

//
// Constants.
//

const LAYOUTS: { value: LayoutId; label: Text }[] = [
  { value: "places", label: t`A: Places` },
  { value: "columns", label: t`B: Columns` },
  { value: "anew", label: t`Laid Out Anew` },
];
const SHOWN: { value: "open" | "closed"; label: Text }[] = [{ value: "open", label: t`Open` }, { value: "closed", label: t`Closed` }];
const PRESSES: { value: PressDoes; label: Text }[] = [{ value: "goes", label: t`Goes to It` }, { value: "closes", label: t`Closes It` }];

//
// Props.
//

interface OverviewControlsProps {
  readonly overview: Overview;
  readonly pressDoes: PressDoes;
  readonly onPressDoesChange: (pressDoes: PressDoes) => void;
}

interface ChoiceProps<V extends string> {
  readonly label: Text;
  readonly options: { value: V; label: Text }[];
  readonly value: V;
  readonly testID: string;
  readonly onChange: (value: V) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  flex-wrap
  items-end
  gap-4
`;

const Cell = tiwi(Column)`
  items-start
  gap-related
`;

const Label = tiwi.text`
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

function Choice<V extends string>(props: ChoiceProps<V>) {
  const { label, options, value, testID, onChange } = props;
  return (
    <Cell>
      <Label>{label}</Label>
      <SegmentedControl label={label} options={options} value={value} size="small" testID={testID} onChange={onChange} />
    </Cell>
  );
}

export const OverviewControls: FC<OverviewControlsProps> = props => {
  const { overview, pressDoes, onPressDoesChange } = props;
  const { layout, set, isOpen, change } = overview;
  return (
    <Layout>
      <Choice label={t`Layout`} options={LAYOUTS} value={layout} testID="overview-choose-layout" onChange={overview.onLayout} />
      <Choice label={t`Windows`} options={SETS} value={set} testID="overview-choose-set" onChange={overview.onSet} />
      <Choice label={t`The overview is`} options={SHOWN} value={isOpen ? "open" : "closed"} testID="overview-choose-open" onChange={value => overview.onOpenChange(value === "open")} />
      <Choice label={t`Pressing a window`} options={PRESSES} value={pressDoes} testID="overview-choose-press" onChange={onPressDoesChange} />
      <Button size="small" testID="overview-move-front" onPress={overview.onMoveFront}>{t`Move the Front Window`}</Button>
      <Cell>
        <Label>{t`Moved by the last change`}</Label>
        <Moved testID="overview-moved">{change ? t`${change.moved} of the ${plural(change.others, { one: "# other window", other: "# other windows" })}` : t`Nothing has changed yet`}</Moved>
      </Cell>
    </Layout>
  );
};
