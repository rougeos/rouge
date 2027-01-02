import type { FC } from "react";
import { Section, SectionRow, Slider, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useDockSettings } from "./useDockSettings.ts";

//
// Style.
//

const SizeControl = tiwi.view`
  w-[240px]
  shrink-0
`;

//
// Component.
//

export const DockPage: FC = () => {
  const { size, smallest, largest, isHiding, isFull, onSize, onHiding } = useDockSettings();

  return (
    // Under the rows, so that the slider stays under the pointer when the line comes.
    <Section note={isFull ? t`The Dock is full, so its icons are smaller.` : undefined} isStatus testID="settings-dock">
      <SectionRow label={t`Size`} isLabelOfControl testID="settings-dock-size-row">
        <SizeControl role="none">
          <Slider label={t`Size`} value={size} min={smallest} max={largest} step={1} testID="settings-dock-size" onChange={onSize} />
        </SizeControl>
      </SectionRow>
      <SectionRow label={t`Hide the Dock Automatically`} isLabelOfControl testID="settings-dock-hide-row">
        <Switch label={t`Hide the Dock Automatically`} isChecked={isHiding} testID="settings-dock-hide" onChange={onHiding} />
      </SectionRow>
    </Section>
  );
};
