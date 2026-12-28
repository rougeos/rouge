import type { FC } from "react";
import { Column, Section, SectionRow, Slider, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { isolated } from "@rouge-kit/system";
import { AreaTile } from "./areaTile.tsx";
import { useSoundOutput, type Output } from "./useSoundOutput.ts";

//
// Props.
//

export interface SoundPageProps {
  readonly output: Output;
}

//
// Style.
//

const Volume = tiwi(Column)`
  w-[180px]
`;

//
// Component.
//

export const SoundPage: FC<SoundPageProps> = props => {
  const { output } = props;
  const { value, refusal, isPending, onVolume, onMute } = useSoundOutput(output);
  const device = value.kind === "value" && value.value.isPresent ? value.value : undefined;
  const volume = device?.volume;
  const percent = volume !== undefined ? Math.round(volume * 100) : undefined;
  const picture = <AreaTile area="sound" hasNoBattery={false} isLarge />;
  const note = isPending ? t`Changing sound output…`
    : refusal?.kind === "unknown" ? t`The sound service did not confirm the change.`
    : refusal?.kind === "unavailable" ? t`The change could not be sent.`
    : refusal ? t`The sound service could not apply the change.`
    : undefined;

  return (
    <Section title={t`Output`} note={note} testID="settings-output">
      {device ? (
        <>
          <SectionRow label={t`Play Through`} detail={device.name ? isolated(device.name) : t`Device name unknown`}
            picture={picture} isDetailClamped testID="settings-sound-device" />
          <SectionRow label={t`Volume`} isLabelOfControl={volume !== undefined}
            value={percent !== undefined ? t`${percent}%` : t`Unknown`} testID="settings-sound-volume-row">
            {volume !== undefined && (
              <Volume role="none">
                <Slider key={device.name} label={t`Volume`} value={Math.min(volume, 1)} step={0.01} isDisabled={!onVolume}
                  testID="settings-sound-volume" onChangeEnd={onVolume} />
              </Volume>
            )}
          </SectionRow>
          <SectionRow label={t`Mute`} isLabelOfControl={device.isMuted !== undefined}
            value={device.isMuted === undefined ? t`Unknown` : undefined} testID="settings-sound-mute-row">
            {device.isMuted !== undefined && (
              <Switch label={t`Mute`} isChecked={device.isMuted} isDisabled={!onMute} testID="settings-sound-mute" onChange={onMute} />
            )}
          </SectionRow>
        </>
      ) : (
        <SectionRow picture={picture} testID="settings-sound-status"
          label={value.kind === "noService" ? t`Sound service unavailable`
            : value.kind === "unknown" ? t`Sound output unknown` : t`No output device`} />
      )}
    </Section>
  );
};
