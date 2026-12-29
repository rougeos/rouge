// The default output's volume, as a bar. Muted, the bar stands at nothing, and setting a level
// ends the mute, as the volume's keys do.
import type { FC } from "react";
import { volume1, volume2, volumeX, type Icon } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { LevelBar } from "./levelBar.tsx";
import { useVolume } from "./useVolume.ts";

//
// Constants.
//

/** Up to here the speaker has one wave: as the overlay of the volume's keys has it. */
const LOW = 6 / 16;

const iconOf = (level: number): Icon => (level === 0 ? volumeX : level <= LOW ? volume1 : volume2);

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

  return level === undefined ? null : <LevelBar label={t`Volume`} icon={iconOf(level)} value={level} testID={testID} onChange={setLevel} />;
};
