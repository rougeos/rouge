// Wi-Fi's item at the bar's end, before the battery: the signal of the network joined, and on a press
// the menu the column's tile has too. Nothing without the network service or a Wi-Fi device, nothing
// before the service's first word, and nothing while its state is not known: an item is a claim.
import { useState, type FC } from "react";
import { ethernetPort, wifiZero, type FilledIcon } from "@rouge-kit/icons";
import { Icon, Menu, Pressable } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { useWifi } from "@rouge-kit/shell-controls/useWifi";
import { wifiEntries, wifiGlyph, wifiPick } from "@rouge-kit/shell-controls/wifiMenu";
import { WifiPassword } from "@rouge-kit/shell-controls/wifiPassword";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

// Wi-Fi on and nothing joined: the empty fan, whole, at the secondary ink (design/status-items.md,
// section 4.1). `wifiZero`'s own parts are all faint, which on the bar's black all but vanishes.
const NOT_CONNECTED: FilledIcon = { name: "wifi-zero-bar", o: "", f: wifiZero.faint ?? "" };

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
      secondary: `text-white/58`,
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
  const { shown, isOn, question } = controller;
  if (shown.kind === "absent" || shown.kind === "unknown") {
    return undefined;
  }
  const name = shown.kind === "joined" || shown.kind === "joining" ? shown.name : "";
  const label = shown.kind === "cable" ? t`Network: connected by cable`
    : shown.kind === "heldOff" || shown.kind === "off" ? t`Wi-Fi off`
    : shown.kind === "notJoined" ? t`Wi-Fi, not connected`
    : shown.kind === "joining" ? t`Wi-Fi, connecting to ${name}`
    : shown.internet === "none" ? t`Wi-Fi ${name}, no internet connection`
    : shown.internet === "signIn" ? t`Wi-Fi ${name}, sign in required`
    : t`Wi-Fi ${name}`;
  const isUnconnected = shown.kind === "notJoined" || shown.kind === "joining";
  const glyph = shown.kind === "cable" ? ethernetPort : isUnconnected ? NOT_CONNECTED : wifiGlyph(shown, isOn);

  return (
    <>
      <Menu
        label={label}
        entries={wifiEntries(controller)}
        align="end"
        isInitiallyOpen={isMenuInitiallyOpen}
        testID="menu-bar-wifi"
        trigger={
          <ItemBox label={label} $ink={isUnconnected ? "secondary" : "full"} testID="menu-bar-wifi-item">
            <Icon icon={glyph} />
          </ItemBox>
        }
        onAction={wifiPick(controller)}
        onOpenChange={setIsMenuOpen}
      />
      {question ? <WifiPassword question={question} anchor="menu-bar-wifi" testID="menu-bar-wifi-password" /> : undefined}
    </>
  );
};
