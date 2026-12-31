// The Wi-Fi tile: the network joined, or why there is none. A press turns Wi-Fi on or off, and the
// chevron opens the same menu as the bar's item.
import { useState, type FC, type Ref } from "react";
import type { HostNode } from "@rouge-kit/react";
import { wifi } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { DEVICE_MENU_WIDTH } from "./menuNote.ts";
import { QuickTile, type QuickTileState } from "./quickTile.tsx";
import { useWifi } from "./useWifi.ts";
import { useSettingsRow } from "./useSettingsRow.ts";
import { wifiEntries, wifiGlyph, wifiPick } from "./wifiMenu.ts";
import { WifiPassword } from "./wifiPassword.tsx";

//
// Props.
//

interface WifiTileProps {
  readonly toggleRef: Ref<HostNode>;
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  readonly testID: string;
}

//
// Component.
//

export const WifiTile: FC<WifiTileProps> = props => {
  const { toggleRef, isMenuInitiallyOpen, testID } = props;
  const [isMenuOpen, setIsMenuOpen] = useState(!!isMenuInitiallyOpen);
  const controller = useWifi(isMenuOpen);
  const settings = useSettingsRow("wifi");
  const { shown, isOn, isBusy, question, setOn } = controller;
  if (shown.kind === "absent") {
    return null;
  }
  const isUnavailable = shown.kind === "unknown" || shown.kind === "heldOff";
  const state: QuickTileState = isUnavailable ? "unavailable" : isBusy ? "busy" : isOn ? "on" : "off";
  const status = shown.kind === "unknown" ? t`Not Available`
    : shown.kind === "heldOff" ? t`Off by a Switch`
    : !isOn ? (isBusy ? t`Turning On…` : t`Off`)
    : shown.kind === "joining" ? t`Connecting…`
    : shown.kind !== "joined" ? t`Not Connected`
    : shown.internet === "none" ? t`No Internet`
    : shown.internet === "signIn" ? t`Sign In Required`
    : shown.name;

  return (
    <>
      <QuickTile
        label={t`Wi-Fi`}
        status={status}
        icon={wifi}
        filledIcon={wifiGlyph(shown, isOn)}
        state={state}
        menuLabel={t`Wi-Fi Options`}
        menu={wifiEntries(controller, settings)}
        menuMinWidth={DEVICE_MENU_WIDTH}
        isMenuInitiallyOpen={isMenuInitiallyOpen}
        toggleRef={toggleRef}
        isFixedWidth
        testID={testID}
        onToggle={() => setOn(!isOn)}
        onMenu={wifiPick(controller, settings)}
        onMenuOpenChange={setIsMenuOpen}
      />
      {question ? <WifiPassword question={question} anchor={testID} testID={`${testID}-password`} /> : undefined}
    </>
  );
};
