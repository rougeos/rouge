// The Sound tile: the output in use, or why nothing is heard. A press mutes or unmutes, and the
// chevron opens the same menu as the bar's item.
import { useState, type FC, type Ref } from "react";
import type { HostNode } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { soundDeviceName } from "@rouge-kit/system";
import { QuickTile } from "./quickTile.tsx";
import { SOUND_MENU_MAX_WIDTH, soundEntries, soundPick } from "./soundMenu.ts";
import { soundGlyph } from "./soundModel.ts";
import { useSound } from "./useSound.ts";

//
// Props.
//

interface SoundTileProps {
  readonly toggleRef: Ref<HostNode>;
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  readonly testID: string;
}

//
// Component.
//

export const SoundTile: FC<SoundTileProps> = props => {
  const { toggleRef, isMenuInitiallyOpen, testID } = props;
  const [isMenuOpen, setIsMenuOpen] = useState(!!isMenuInitiallyOpen);
  const controller = useSound(isMenuOpen);
  const { state, output, level, setMuted } = controller;
  if (state !== "there") {
    return null;
  }
  const status = !output ? t`No Output`
    : output.isMuted ? t`Muted`
    : soundDeviceName(output) ?? t`On`;

  return (
    <QuickTile
      label={t`Sound`}
      status={status}
      icon={soundGlyph(level, !!output?.isMuted)}
      state={!output ? "unavailable" : output.isMuted ? "off" : "on"}
      menuLabel={t`Sound Options`}
      menu={soundEntries(controller)}
      menuMaxWidth={SOUND_MENU_MAX_WIDTH}
      isMenuInitiallyOpen={isMenuInitiallyOpen}
      toggleRef={toggleRef}
      isFixedWidth
      testID={testID}
      onToggle={() => setMuted(!output?.isMuted)}
      onMenu={soundPick(controller)}
      onMenuOpenChange={setIsMenuOpen}
    />
  );
};
