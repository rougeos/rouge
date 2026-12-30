// The switch for our colors in the apps built on libadwaita (T482, D223), as a row of the Appearance page that
// Settings has not got yet. Off at first; high contrast takes the colors away, so the row then says why it does nothing.
import type { FC } from "react";
import { Section, SectionRow, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";

//
// Props.
//

interface OtherAppsColorsProps {
  readonly isOn: boolean;
  readonly isHighContrast: boolean;
  readonly onChange: (isOn: boolean) => void;
}

//
// Component.
//

export const OtherAppsColors: FC<OtherAppsColorsProps> = props => {
  const { isOn, isHighContrast, onChange } = props;
  const detail = isHighContrast ? t`Not used while High Contrast is on` : t`An open app changes when you open it again`;

  return (
    <Section note={t`Apps made for the GNOME desktop use the colors of this one. Some may look wrong: turn this off to give them back their own.`}>
      <SectionRow label={t`System Colors in Other Apps`} detail={detail} isDisabled={isHighContrast} isLabelOfControl>
        <Switch label={t`System Colors in Other Apps`} isChecked={isOn} isDisabled={isHighContrast} size="small" onChange={onChange} />
      </SectionRow>
    </Section>
  );
};
