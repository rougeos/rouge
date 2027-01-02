import { useCallback, useState, type FC } from "react";
import {
  CloseWindow, command, CommandWindow, Copy, Cut, defineShortcuts, item, Paste, Quit, Redo, role, SelectAll, separator,
  STANDARD_ALTERNATES, STANDARD_SHORTCUTS, Undo, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import {
  barMetrics, Column, Pressable, Row, SearchField, useMetrics, WindowContent, WindowFrame,
} from "@rouge-kit/components";
import { searchKey, t, Tr } from "@rouge-kit/intl";
import { Window, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Accounts, AccountsService, AnswersService, appReopening, keyboard, Network, ServiceAddress } from "@rouge-kit/system";
import type { Bluetooth } from "@rouge-kit/system/bluetooth";
import { AccountPage } from "./accountPage.tsx";
import { AreaTile } from "./areaTile.tsx";
import { BluetoothPage } from "./bluetoothPage.tsx";
import { DeveloperMode } from "./developerMode.tsx";
import { DockPage } from "./dockPage.tsx";
import { EnvironmentPage, type EnvironmentPageProps } from "./environmentPage.tsx";
import { GeneralPage } from "./generalPage.tsx";
import { KeyboardPage } from "./keyboardPage.tsx";
import { PasswordPage } from "./passwordPage.tsx";
import { PermissionsPage } from "./permissionsPage.tsx";
import { PowerPage } from "./powerPage.tsx";
import { SettingsPage } from "./settingsPage.tsx";
import { SoundPage } from "./soundPage.tsx";
import { useAccount } from "./useAccount.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useChangePassword } from "./useChangePassword.ts";
import { useDeveloperMode } from "./useDeveloperMode.ts";
import { AREAS, useSettingsWindow, type WindowState } from "./useSettingsWindow.ts";
import { useSleepTimes } from "./useSleepTimes.ts";
import type { Output } from "./useSoundOutput.ts";
import { WifiPage } from "./wifiPage.tsx";

//
// Constants.
//

const Find = command("edit.find", { title: t`Find` });
const KEYMAP = defineShortcuts([Find, Undo, Redo, Cut, Copy, Paste, SelectAll, CloseWindow, Quit], {
  "edit.find": "Mod+F",
  "edit.undo": STANDARD_SHORTCUTS["edit.undo"],
  "edit.redo": STANDARD_SHORTCUTS["edit.redo"],
  "edit.cut": STANDARD_SHORTCUTS["edit.cut"],
  "edit.copy": STANDARD_SHORTCUTS["edit.copy"],
  "edit.paste": STANDARD_SHORTCUTS["edit.paste"],
  "edit.selectAll": STANDARD_SHORTCUTS["edit.selectAll"],
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
}, {
  "edit.redo": STANDARD_ALTERNATES["edit.redo"],
});
const MENUS: readonly MenuBarMenu[] = [
  { title: t`Settings`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
  {
    title: t({ context: "menu title" })`Edit`,
    items: [
      role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll"), separator,
      item(Find),
    ],
  },
];

// The app ends with this window.
const onClose = () => {};

//
// Props.
//

export interface SettingsProps extends EnvironmentPageProps {
  readonly saved: WindowState;
  readonly output: Output;
  readonly sleep: ServiceAddress;
  readonly accounts: Accounts;
  readonly accountsService: Pick<AccountsService, "setPassword" | "turnOnDevMode" | "turnOffDevMode">;
  readonly answersService: Pick<AnswersService, "save">;
  readonly network: Network;
  readonly bluetooth: Bluetooth;
  readonly keyboardSettings: typeof keyboard.settings;
  readonly reopeningSettings: typeof appReopening.settings;
  readonly releaseStartupWatch?: () => void;
  /** Lists the Dock's page. The running app leaves it out until the page is wired to the Dock (T3183). */
  readonly hasDockPage?: boolean;
  /** On the canvas: the window is drawn at this size, and none is opened. */
  readonly canvasSize?: WindowSize;
}

//
// Style.
//

const Body = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const SidePane = tiwi(Column)`
  w-[236px]
  shrink-0
  h-full
  gap-px
`;

const SearchBox = tiwi(Column)`
  shrink-0
  px-2.5
  pt-0.5
  pb-2
`;

const AreaRow = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-2
  mx-row-inset
  px-row
  h-7
  rounded-md
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring

  ${{
    selected: "bg-fill-3",
  }}
`;

const AreaName = tiwi.text`
  text-xs
  text-primary
  truncate
  shrink
`;

const NoResults = tiwi.text`
  px-4
  text-xs
  text-secondary
  whitespace-normal
`;

// The card reaches past the frame's empty toolbar. The sidebar starts
// under the lights, with the title on their centre line in the card.
const FullHeight = tiwi(Column)`
  grow
  min-w-0
  pt-2
`;

//
// Component.
//

export const Settings: FC<SettingsProps> = props => {
  const { saved, output, sleep, accounts, accountsService, answersService, network, bluetooth,
    keyboardSettings, reopeningSettings, environmentsService, linksService, releaseStartupWatch, hasDockPage, canvasSize } = props;
  const [query, setQuery] = useState("");
  const clearSearch = useCallback(() => setQuery(""), []);
  const { size, area: requested, open, keep } = useSettingsWindow(saved, clearSearch);
  const registry = useCommandRegistry(KEYMAP, canvasSize ? undefined : MENUS);
  const bar = barMetrics(useMetrics("large").height);
  const battery = useBatteryStatus();
  const times = useSleepTimes(sleep);
  const account = useAccount(accounts, releaseStartupWatch);
  const area = requested === "environments" && !account.hasDevMode ? "account"
    : requested === "dock" && !hasDockPage ? "general" : requested;
  const mode = useDeveloperMode(accounts, accountsService, area === "account");
  const change = useChangePassword(accounts, accountsService, area === "password");
  const hasNoBattery = battery.status === "noBattery";
  const areas = {
    general: { name: t`General`, terms: [t`Apps`, t`Open Apps Again When You Sign In`] },
    dock: { name: t`Dock`, terms: [t`Size`, t`Hide the Dock Automatically`, t`Desktop`] },
    battery: { name: hasNoBattery ? t`Power` : t`Battery`, terms: [t`Power`, t`Battery`, t`Sleep`, t`Health`, t`Charge`] },
    sound: { name: t`Sound`, terms: [t`Output`, t`Volume`, t`Mute`] },
    wifi: { name: t`Wi-Fi`, terms: [t`WiFi`, t`Wireless`, t`Network`, t`Internet`] },
    bluetooth: { name: t`Bluetooth`, terms: [t`Devices`, t`Paired Devices`] },
    keyboard: { name: t`Keyboard`, terms: [t`Layout`, t`Typing`, t`Input Methods`, t`Language`] },
    account: { name: t`Account`, terms: [t`Account Type`, t`Developer Mode`] },
    password: { name: t`Password`, terms: [t`Change My Password`, t`Change Password`, t`Account`, t`Sign In`] },
    environments: { name: t`Environments`, terms: [t`Development Environments`, t`Terminal`, t`Linked Apps`, t`Base Image`] },
    permissions: { name: t`App Permissions`, terms: [t`Privacy`, t`Microphone`, t`Confirm Identity`, t`Ask you to confirm it’s you`] },
  };
  const title = areas[area].name;
  const term = searchKey(query.trim());
  const results = AREAS.filter(id => {
    if (id === "dock" && !hasDockPage) {
      return false;
    }
    if (id === "environments" && !account.hasDevMode) {
      return false;
    }
    if (id === "account" && account.isAdministrator === undefined && area !== "account") {
      return false;
    }
    const { name, terms } = areas[id];
    return [name, ...terms].some(label => searchKey(String(label)).includes(term));
  });

  const content = (
      <CommandWindow registry={registry}>
        <WindowFrame title={t`Settings`} isAppWindow={!canvasSize} width={canvasSize?.width} height={canvasSize?.height} layout="unified" toolbar={<Row role="none" />} testID="settings">
          <Body role="none">
            <SidePane role="group" aria-label={t`Settings areas`}>
              <SearchBox role="none">
                <SearchField findCommand={Find} value={query} size="large" label={t`Search Settings`} placeholder={t`Search`} testID="settings-search"
                  onChange={setQuery} onSubmit={() => {
                    if (results[0]) {
                      open(results[0]);
                    }
                  }} />
              </SearchBox>
              {results.map(id => (
                <AreaRow key={id} label={areas[id].name} isSelected={area === id} $selected={area === id}
                  testID={`settings-area-${id}`} onPress={() => open(id)}>
                  <AreaTile area={id} hasNoBattery={hasNoBattery} />
                  <AreaName>{areas[id].name}</AreaName>
                </AreaRow>
              ))}
              {results.length === 0 && <NoResults><Tr>No settings found</Tr></NoResults>}
            </SidePane>
            <FullHeight role="none" style={{ mt: -bar.height }}>
              <WindowContent testID="settings-content">
                {area === "environments" ? (
                  <EnvironmentPage environmentsService={environmentsService} linksService={linksService} />
                ) : (
                  <SettingsPage key={area} title={title}>
                    {area === "general" && <GeneralPage reopeningSettings={reopeningSettings} />}
                    {area === "dock" && <DockPage />}
                    {area === "battery" && <PowerPage battery={battery} times={times} />}
                    {area === "sound" && <SoundPage output={output} />}
                    {area === "wifi" && <WifiPage network={network} />}
                    {area === "bluetooth" && <BluetoothPage bluetooth={bluetooth} />}
                    {area === "keyboard" && <KeyboardPage accounts={accounts} keyboardSettings={keyboardSettings} />}
                    {area === "permissions" && <PermissionsPage answersService={answersService} />}
                    {area === "account" && (
                      <AccountPage isAdministrator={account.isAdministrator} isChecking={account.isChecking} onRetry={account.onRetry}>
                        <DeveloperMode isOn={mode.isOn} isConfirming={mode.isConfirming} isPending={mode.isPending}
                          canChange={mode.canChange} password={mode.password} seconds={mode.seconds} result={mode.result}
                          onChange={mode.onChange} onCancel={mode.onCancel} onSubmit={mode.onSubmit} onRefresh={mode.onRefresh} />
                      </AccountPage>
                    )}
                    {area === "password" && (
                      <PasswordPage status={change.status} isKnownToAdministrator={change.isKnownToAdministrator}
                        password={change.password} newPassword={change.newPassword} repeat={change.repeat}
                        isPending={change.isPending} canChange={change.canChange} seconds={change.seconds}
                        result={change.result} invalid={change.invalid} onSubmit={change.onSubmit} onCancel={change.onCancel} />
                    )}
                  </SettingsPage>
                )}
              </WindowContent>
            </FullHeight>
          </Body>
        </WindowFrame>
      </CommandWindow>
  );

  return canvasSize ? content : (
    <Window title={t`Settings`} initialSize={size} onClose={onClose} onResizeEnd={keep}>{content}</Window>
  );
};
