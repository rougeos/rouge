// Wi-Fi's menu opened from its tile in the Control Center, at the width it shares with the bar's
// (T2748): the column is 392 pt wide, with the desktop at its start. Made up.
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useSettingsRow } from "./useSettingsRow.ts";
import { useWifi } from "./useWifi.ts";
import { WifiTile } from "./wifiTile.tsx";

//
// Style.
//

const Screen = tiwi.view`
  flex
  flex-row
  justify-end
  w-[520px]
  h-[220px]
  bg-[#3d4a5c]
`;

const Black = tiwi.view`
  flex
  flex-row
  items-start
  w-[392px]
  px-4
  pt-3
  bg-black
`;

//
// Entries.
//

export const TileMenu = entry("Control Center: Wi-Fi's menu from its tile (T2748)", () => (
  <Preview>
    <Fakes fakes={[
      fake(useWifi, () => ({ shown: { kind: "notJoined" }, isOn: true, cable: undefined, isHeldOff: false, rows: [], isBusy: false, failure: undefined, question: undefined, setOn: () => undefined, join: () => undefined })),
      fake(useSettingsRow, () => ({ isOffered: true, open: () => undefined })),
    ]}>
      <Screen role="none">
        <Black appearance="dark">
          <WifiTile toggleRef={() => undefined} isMenuInitiallyOpen testID="menu-width-wifi" />
        </Black>
      </Screen>
    </Fakes>
  </Preview>
), { group: "Desktop/Control Center", size: [568, 268], padding: 24, background: "sunken" });
