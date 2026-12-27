// Wi-Fi's item at the bar's end, before the battery: the signal of the network joined, and on a press
// the menu the column's tile has too. Nothing without the network service or a Wi-Fi device, and
// nothing before the service's first word.
import { useState, type FC } from "react";
import { ethernetPort } from "@rouge-kit/icons";
import { Icon, Menu, Pressable } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { useWifi } from "@rouge-kit/shell-controls/useWifi";
import { wifiEntries, wifiGlyph, wifiPick } from "@rouge-kit/shell-controls/wifiMenu";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface WifiStatusProps {
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
}

//
// Style.
//

// The bar's menu title, as the clock's (clock.tsx): it reaches into the bar's spacing, so the glyph
// stands where it would as a picture alone.
const ItemBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  px-2
  -ms-2
  -me-2
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12

  ${{
    ink: {
      full: `text-white/90`,
      dim: `text-white/40`,
    },
  }}
`;

//
// Component.
//

export const WifiStatus: FC<WifiStatusProps> = props => {
  const { isMenuInitiallyOpen } = props;
  const [isMenuOpen, setIsMenuOpen] = useState(!!isMenuInitiallyOpen);
  const controller = useWifi(isMenuOpen);
  const { shown, isOn } = controller;
  if (shown.kind === "absent") {
    return undefined;
  }
  const name = shown.kind === "joined" || shown.kind === "joining" ? shown.name : "";
  const label = shown.kind === "unknown" ? t`Wi-Fi, status not available`
    : shown.kind === "cable" ? t`Network: connected by cable`
    : shown.kind === "heldOff" || shown.kind === "off" ? t`Wi-Fi off`
    : shown.kind === "notJoined" ? t`Wi-Fi, not connected`
    : shown.kind === "joining" ? t`Wi-Fi, connecting to ${name}`
    : shown.internet === "none" ? t`Wi-Fi ${name}, no internet connection`
    : shown.internet === "signIn" ? t`Wi-Fi ${name}, sign in required`
    : t`Wi-Fi ${name}`;
  const isDim = shown.kind === "unknown" || shown.kind === "notJoined" || shown.kind === "joining";

  return (
    <Menu
      label={label}
      entries={wifiEntries(controller)}
      align="end"
      isInitiallyOpen={isMenuInitiallyOpen}
      testID="menu-bar-wifi"
      trigger={
        <ItemBox label={label} $ink={isDim ? "dim" : "full"} testID="menu-bar-wifi-item">
          <Icon icon={shown.kind === "cable" ? ethernetPort : wifiGlyph(shown, isOn)} />
        </ItemBox>
      }
      onAction={wifiPick(controller)}
      onOpenChange={setIsMenuOpen}
    />
  );
};
