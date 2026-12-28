// Wi-Fi on the canvas (T1897): the bar's item and the column's tile, each with its menu open, for
// every state of the drawing (design/status-items.md, section 4.1). Both over a fake of their one
// controller, with made-up networks; a snapshot draws each in light and in dark.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes, usePassword } from "@rouge-kit/react";
import { useWifi, type WifiController } from "@rouge-kit/shell-controls/useWifi";
import type { WifiRow } from "@rouge-kit/shell-controls/wifiModel";
import { WifiPassword } from "@rouge-kit/shell-controls/wifiPassword";
import { WifiTile } from "@rouge-kit/shell-controls/wifiTile";
import { tiwi } from "@rouge-kit/style";
import { WifiStatus } from "./wifiStatus.tsx";

//
// Constants.
//

const row = (name: string, bars: 1 | 2 | 3, more: Partial<WifiRow> = {}): WifiRow => ({
  key: name, name: { text: name, bytes: name }, security: "password", bars, savedId: undefined,
  hasWrongPassword: false, isJoined: false, isGone: false, ...more,
});

const ROWS: readonly WifiRow[] = [
  row("Home", 3, { savedId: "a", isJoined: true }),
  row("Studio", 2, { savedId: "b" }),
  row("Corner Cafe", 2, { security: "open" }),
  row("Neighbors", 1),
  row("Old Office", 1, { savedId: "c", hasWrongPassword: true }),
  row("Printer", 1, { security: "open", isGone: true }),
];

const ON: WifiController = {
  shown: { kind: "joined", name: "Home", bars: 3, internet: "usual" }, isOn: true, rows: ROWS,
  isBusy: false, failure: undefined, setOn: () => undefined, join: () => undefined,
};

const NOT_JOINED: WifiController = { ...ON, shown: { kind: "notJoined" }, rows: ROWS.map(one => ({ ...one, isJoined: false })) };

//
// Controller.
//

// The switch works in a preview, so that a round can turn it: off, the list goes; on, it comes.
function useTurnable(given: WifiController): WifiController {
  const [isOn, setOn] = useState(given.isOn);
  if (isOn === given.isOn) return { ...given, setOn };
  return isOn
    ? { ...given, isOn, setOn, shown: { kind: "notJoined" }, rows: NOT_JOINED.rows }
    : { ...given, isOn, setOn, shown: { kind: "off" }, rows: [] };
}

//
// Props.
//

interface CaseProps {
  readonly controller: WifiController;
}

interface AskedProps {
  readonly isJoining: boolean;
  readonly isWrong: boolean;
  readonly hasShowSwitch: boolean;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
`;

// The bar's black, with the item at its end, where the menu has its room below.
const Bar = tiwi.view`
  flex
  flex-row
  justify-end
  w-[360px]
  h-7
  px-4
  bg-black
`;

const Column = tiwi.view`
  w-[392px]
  h-[420px]
  p-4
  bg-black
  rounded-xl
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { controller } = props;
  return (
    <Preview>
      <Fakes fakes={[fake(useWifi, () => useTurnable(controller))]}>
        <Page role="none">
          <Bar role="none">
            <WifiStatus isMenuInitiallyOpen />
          </Bar>
          <Column appearance="dark">
            <WifiTile toggleRef={() => undefined} isMenuInitiallyOpen testID="wifi-tile" />
          </Column>
        </Page>
      </Fakes>
    </Preview>
  );
};

// The question for a password at the bar's item, its menu gone.
const Asked: FC<AskedProps> = props => {
  const { isJoining, isWrong, hasShowSwitch } = props;
  const password = usePassword();
  return (
    <Preview>
      <Fakes fakes={[fake(useWifi, () => NOT_JOINED)]}>
        <Bar role="none">
          <WifiStatus />
        </Bar>
        <WifiPassword
          name="Neighbors"
          password={password}
          anchor="menu-bar-wifi"
          isJoining={isJoining}
          isWrong={isWrong}
          hasShowSwitch={hasShowSwitch}
          testID="wifi-password"
          onJoin={() => undefined}
          onCancel={() => undefined}
        />
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Wi-Fi", size: [820, 480] as [number, number], padding: 24, background: "sunken" as const };

export const Joined = entry("Joined", () => <Case controller={ON} />, OPTIONS);

export const Weak = entry("Joined, weak signal", () => <Case controller={{ ...ON, shown: { kind: "joined", name: "Home", bars: 1, internet: "usual" } }} />, OPTIONS);

export const NoInternet = entry("Joined, no internet", () => <Case controller={{ ...ON, shown: { kind: "joined", name: "Home", bars: 2, internet: "none" } }} />, OPTIONS);

export const SignIn = entry("Joined, sign in required", () => <Case controller={{ ...ON, shown: { kind: "joined", name: "Home", bars: 3, internet: "signIn" } }} />, OPTIONS);

export const NotJoined = entry("Not connected", () => <Case controller={NOT_JOINED} />, OPTIONS);

export const Joining = entry("Connecting", () => <Case controller={{ ...NOT_JOINED, shown: { kind: "joining", name: "Studio" }, isBusy: true }} />, OPTIONS);

export const Failed = entry("A join that failed", () => <Case controller={{ ...NOT_JOINED, failure: { kind: "join", name: "Studio" } }} />, OPTIONS);

export const Off = entry("Off", () => <Case controller={{ ...ON, shown: { kind: "off" }, isOn: false, rows: [] }} />, OPTIONS);

export const HeldOff = entry("Off by a switch", () => <Case controller={{ ...ON, shown: { kind: "heldOff" }, isOn: false, rows: [] }} />, OPTIONS);

export const Cable = entry("Connected by cable", () => <Case controller={{ ...NOT_JOINED, shown: { kind: "cable" } }} />, OPTIONS);

export const Unknown = entry("Status not known, no item", () => <Case controller={{ ...ON, shown: { kind: "unknown" }, isOn: undefined, rows: [] }} />, OPTIONS);

const ASKED = { ...OPTIONS, size: [420, 320] as [number, number] };

export const AskedPlain = entry("Password, without Show Password", () => <Asked isJoining={false} isWrong={false} hasShowSwitch={false} />, ASKED);

export const AskedShow = entry("Password, with Show Password", () => <Asked isJoining={false} isWrong={false} hasShowSwitch />, ASKED);

export const AskedJoining = entry("Password, joining", () => <Asked isJoining isWrong={false} hasShowSwitch />, ASKED);

export const AskedWrong = entry("Password, wrong", () => <Asked isJoining={false} isWrong hasShowSwitch />, ASKED);
