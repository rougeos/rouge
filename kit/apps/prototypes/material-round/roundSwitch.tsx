// One question of T1604's round over its answers, above the screen so that it covers nothing of it.
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column, SegmentedControl } from "@rouge-kit/components";

//
// Props.
//

interface RoundSwitchProps<V extends string> {
  readonly label: Text;
  readonly options: { value: V; label: Text }[];
  readonly value: V;
  readonly testID: string;
  readonly onChange: (value: V) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export function RoundSwitch<V extends string>(props: RoundSwitchProps<V>) {
  const { label, options, value, testID, onChange } = props;

  return (
    <Layout>
      <Label>{label}</Label>
      <SegmentedControl label={label} options={options} value={value} size="small" testID={testID} onChange={onChange} />
    </Layout>
  );
}
