// Sound's item at the bar's end, after Wi-Fi: the speaker as loud as the volume, and on a press the
// menu the column's tile has too. Nothing with no sound server, and nothing before its first word.
import { useState, type FC } from "react";
import { Menu } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { SOUND_MENU_MAX_WIDTH, soundEntries, soundPick } from "@rouge-kit/shell-controls/soundMenu";
import { soundGlyph } from "@rouge-kit/shell-controls/soundModel";
import { useSound } from "@rouge-kit/shell-controls/useSound";
import { StatusItem } from "./statusItem.tsx";

//
// Props.
//

interface SoundStatusProps {
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
}

//
// Component.
//

export const SoundStatus: FC<SoundStatusProps> = props => {
  const { isMenuInitiallyOpen } = props;
  const [isMenuOpen, setIsMenuOpen] = useState(!!isMenuInitiallyOpen);
  const controller = useSound(isMenuOpen);
  const { state, output, level } = controller;
  if (state !== "there") {
    return undefined;
  }
  const percent = Math.round((level ?? 0) * 100);
  const label = !output ? t`Sound, no output` : output.isMuted ? t`Sound, muted` : level === undefined ? t`Sound` : t`Volume ${percent}%`;

  return (
    <Menu
      label={label}
      entries={soundEntries(controller)}
      align="end"
      maxWidth={SOUND_MENU_MAX_WIDTH}
      isInitiallyOpen={isMenuInitiallyOpen}
      testID="menu-bar-sound"
      anchor="menu-bar-sound-shape"
      trigger={<StatusItem label={label} icon={soundGlyph(level, !!output?.isMuted)} isFilled isFaint={false} testID="menu-bar-sound-item" />}
      onAction={soundPick(controller)}
      onOpenChange={setIsMenuOpen}
    />
  );
};
