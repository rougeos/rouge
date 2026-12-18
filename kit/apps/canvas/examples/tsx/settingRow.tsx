// example:start
import { useState, type FC } from "react";
import { Column, Row, Switch } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SettingRowProps {
  readonly title: string;
  readonly detail: string | undefined;
  readonly isOn: boolean;
  readonly isDisabled?: boolean;
  readonly onChange: (isOn: boolean) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  justify-between
  gap-4
  w-80
`;

const Labels = tiwi(Column)`
  gap-0.5
`;

const Title = tiwi.text`
  text-xs
  text-primary

  ${{
    disabled: `text-tertiary`,
  }}
`;

const Detail = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const SettingRow: FC<SettingRowProps> = props => {
  const { title, detail, isOn, isDisabled, onChange } = props;

  return (
    <Layout>
      <Labels>
        <Title $disabled={isDisabled}>{title}</Title>
        {detail ? <Detail>{detail}</Detail> : undefined}
      </Labels>
      <Switch label={title} isChecked={isOn} isDisabled={isDisabled} onChange={onChange} />
    </Layout>
  );
};
// example:end

/** The page's live result: one row, its switch in state (not shown on the page). */
export const SettingRowPreview: FC = () => {
  const [isOn, setIsOn] = useState(true);

  return <SettingRow title="Show previews" detail="The first lines of each message, under its subject." isOn={isOn} onChange={setIsOn} />;
};
