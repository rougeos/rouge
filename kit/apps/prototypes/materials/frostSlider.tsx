// One of the frost round's sliders (T061): its name, its value as a number, and the slider.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Column, Row, Slider } from "@rouge-kit/components";

//
// Props.
//

interface FrostSliderProps {
  readonly label: Text;
  /** The value as it reads, with its unit. */
  readonly reading: Text;
  readonly value: number;
  readonly min: number;
  readonly max: number;
  readonly step: number;
  readonly isDisabled?: boolean;
  readonly testID: string;
  readonly onChange: (value: number) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1
  w-60
`;

const Head = tiwi(Row)`
  items-baseline
  justify-between
`;

const Label = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Reading = tiwi.text`
  text-xs
  text-secondary
  tabular-nums
`;

//
// Component.
//

export const FrostSlider: FC<FrostSliderProps> = props => {
  const { label, reading, value, min, max, step, isDisabled, testID, onChange } = props;

  return (
    <Layout>
      <Head>
        <Label>{label}</Label>
        <Reading testID={`${testID}-reading`}>{reading}</Reading>
      </Head>
      <Slider label={label} value={value} min={min} max={max} step={step} size="small" isDisabled={isDisabled} testID={testID} onChange={onChange} />
    </Layout>
  );
};
