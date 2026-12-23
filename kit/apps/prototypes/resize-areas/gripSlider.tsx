// One of the resize areas' values, to tune (T448): its name as the compositor's control socket
// spells it, a slider from 0 to the compositor's own maximum in half points, and the value.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, Slider } from "@rouge-kit/components";
import { Tr, type Text } from "@rouge-kit/intl";

//
// Props.
//

interface GripSliderProps {
  /** The value's name in the control socket (`corner_inside`), shown as it is. */
  readonly name: string;
  /** What it does, in a few words. */
  readonly label: Text;
  readonly value: number;
  readonly max: number;
  readonly isDisabled?: boolean;
  readonly testID: string;
  readonly onChange: (value: number) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-0.5
`;

const Heading = tiwi(Row)`
  items-baseline
  gap-2
`;

const Name = tiwi.text`
  text-xs
  font-mono
  text-primary
`;

const Label = tiwi.text`
  grow
  text-xs
  text-secondary
  whitespace-normal
`;

const Value = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

export const GripSlider: FC<GripSliderProps> = props => {
  const { name, label, value, max, isDisabled, testID, onChange } = props;

  return (
    <Layout>
      <Heading>
        <Name>{name}</Name>
        <Label>{label}</Label>
        <Value testID={`${testID}-value`}><Tr>{value} pt</Tr></Value>
      </Heading>
      <Slider label={label} value={value} min={0} max={max} step={0.5} size="small" isDisabled={isDisabled} testID={testID} onChange={onChange} />
    </Layout>
  );
};
