import {Toggle} from "@base-ui/react/toggle";
import {ToggleGroup} from "@base-ui/react/toggle-group";
import type {FC} from "react";
import tiwi from "tiwi";
import {useTranslations} from "../i18n";
import type {MessageKey} from "../i18n";
import {APPEARANCE_OPTIONS, useAppearance} from "../lib/appearance";
import type {Appearance} from "../lib/appearance";

//
// Constants.
//

const OPTION_KEYS: Record<Appearance, MessageKey> = {
  system: "shell.appearance.system",
  light: "shell.appearance.light",
  dark: "shell.appearance.dark",
};

//
// Props.
//

interface AppearanceSwitchProps {
  readonly isCompact?: boolean;
  readonly isFullWidth?: boolean;
}

//
// Style.
//

const Track = tiwi(ToggleGroup)`
  border-line-0
  bg-fill-1
  inline-flex
  items-center
  gap-0.5
  rounded-lg
  border
  p-0.5

  ${{
    fullWidth: `
      flex
      w-full
    `,
  }}
`;

const Segment = tiwi(Toggle)`
  text-secondary
  hover:text-primary
  data-[pressed]:bg-material-segment
  data-[pressed]:text-primary
  focus-visible:ring-focus-ring
  rounded-md
  px-2.5
  py-1

  text-xs
  font-medium
  transition-colors

  focus-visible:ring-2
  focus-visible:outline-none
  data-[pressed]:shadow-xs

  ${{
    compact: `
      px-2
      py-0.5
    `,
    fullWidth: `
      min-h-11
      flex-1
      py-2
      text-center
    `,
  }}
`;

//
// Component.
//

function isAppearanceOption(value: string): value is Appearance {
  return value === "system" || value === "light" || value === "dark";
}

export const AppearanceSwitch: FC<AppearanceSwitchProps> = props => {
  const {isCompact, isFullWidth} = props;
  const t = useTranslations();
  const [appearance, setAppearance] = useAppearance();

  const handleValueChange = (nextValues: readonly string[]): void => {
    const selected = nextValues[0];
    if (selected !== undefined && isAppearanceOption(selected)) {
      setAppearance(selected);
    }
  };

  return (
    <Track
      aria-label={t("shell.appearanceGroup")}
      value={[appearance]}
      onValueChange={handleValueChange}
      $fullWidth={isFullWidth}
    >
      {APPEARANCE_OPTIONS.map(option => (
        <Segment
          key={option}
          value={option}
          $compact={isCompact}
          $fullWidth={isFullWidth}
        >
          {t(OPTION_KEYS[option])}
        </Segment>
      ))}
    </Track>
  );
};
