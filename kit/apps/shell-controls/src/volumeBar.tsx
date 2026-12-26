// The default output's volume, as a bar. Muted, the bar stands at nothing, and setting a level
// ends the mute, as the volume's keys do.
import type { FC } from "react";
import { volume2 } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { LevelBar } from "./levelBar.tsx";
import { useVolume } from "./useVolume.ts";

//
// Props.
//

interface VolumeBarProps {
  readonly testID: string;
}

//
// Component.
//

export const VolumeBar: FC<VolumeBarProps> = props => {
  const { testID } = props;
  const { level, setLevel } = useVolume();

  return level === undefined ? null : <LevelBar label={t`Volume`} icon={volume2} value={level} testID={testID} onChange={setLevel} />;
};
