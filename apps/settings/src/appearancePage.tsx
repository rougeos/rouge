// Appearance, the Theme tab (T372): automatic, light or dark, and the accent color.
import type { FC } from "react";
import { Section, SectionRow, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { useAccent } from "@rouge-kit/react";
import type { appearance, wallpaper } from "@rouge-kit/system";
import { AccentChooser } from "./accentChooser.tsx";
import { DEFAULT_ACCENT } from "./accents.ts";
import { ModeChooser } from "./modeChooser.tsx";
import { useAppearance } from "./useAppearance.ts";

//
// Props.
//

export interface AppearancePageProps {
  readonly appearanceSettings: typeof appearance.settings;
  readonly wallpaperSettings: typeof wallpaper.settings;
}

//
// Component.
//

export const AppearancePage: FC<AppearancePageProps> = props => {
  const { appearanceSettings, wallpaperSettings } = props;
  const { value, desktop, refusal, changes } = useAppearance(appearanceSettings, wallpaperSettings);
  const accentInForce = useAccent();

  if (value.kind !== "value" || !changes) {
    return (
      <Section testID="settings-appearance">
        <SectionRow label={value.kind === "noService" ? t`Appearance settings unavailable` : t`Appearance settings unknown`}
          testID="settings-appearance-status" />
      </Section>
    );
  }

  const { colorScheme, accentColor, accentFollowsWallpaper } = value.value;
  const note = refusal?.kind === "unknown" ? t`The change could not be confirmed.`
    : refusal ? t`The change could not be saved.`
    : undefined;

  return (
    <Section note={note} isStatus testID="settings-appearance">
      <SectionRow label={t`Light or Dark`} isWide isLabelOfControl testID="settings-appearance-mode-row">
        <ModeChooser label={t`Light or Dark`} value={colorScheme} desktop={desktop} accent={accentColor ?? accentInForce}
          testID="settings-appearance-mode" onChange={changes.onScheme} />
      </SectionRow>
      <SectionRow label={t`Accent Color`} isLabelOfControl testID="settings-appearance-accent-row">
        <AccentChooser label={t`Accent Color`} value={accentColor ?? DEFAULT_ACCENT}
          testID="settings-appearance-accent" onChange={changes.onAccent} />
      </SectionRow>
      <SectionRow label={t`Match Wallpaper`} detail={t`The accent takes the wallpaper’s color.`} isLabelOfControl
        testID="settings-appearance-match-row">
        <Switch label={t`Match Wallpaper`} isChecked={accentFollowsWallpaper === true} testID="settings-appearance-match"
          onChange={changes.onFollow} />
      </SectionRow>
    </Section>
  );
};
