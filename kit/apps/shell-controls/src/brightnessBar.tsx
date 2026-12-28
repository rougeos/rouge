// The built-in screen's brightness, as a bar.
import type { FC } from "react";
import { sunDim } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { LevelBar } from "./levelBar.tsx";
import { useDisplayBrightness } from "./useDisplayBrightness.ts";

//
// Props.
//

interface BrightnessBarProps {
  readonly testID: string;
}

//
// Component.
//

export const BrightnessBar: FC<BrightnessBarProps> = props => {
  const { testID } = props;
  const { level, setLevel } = useDisplayBrightness();

  return level === undefined ? null : <LevelBar label={t`Brightness`} icon={sunDim} value={level} testID={testID} onChange={setLevel} />;
};
