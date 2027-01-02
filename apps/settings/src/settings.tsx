import { useCallback, useState, type FC } from "react";
import {
  Back, CloseWindow, CommandWindow, Copy, Cut, defineShortcuts, Find, Forward, item, Paste, Quit, Redo, role, SelectAll, separator,
  SHARED_SHORTCUTS, STANDARD_ALTERNATES, STANDARD_SHORTCUTS, Undo, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import {
  Column, NavigationButtons, SearchField, SegmentedControl, Sidebar, SplitView, WindowFrame, WindowHeader,
  type SidebarSection,
} from "@rouge-kit/components";
import { searchKey, t, Tr, type Text } from "@rouge-kit/intl";
import { Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Accounts, AccountsService, AnswersService, appearance, appReopening, keyboard, Network, ServiceAddress, wallpaper } from "@rouge-kit/system";
import type { Bluetooth } from "@rouge-kit/system/bluetooth";
import { AccountPage } from "./accountPage.tsx";
import { AppearancePage } from "./appearancePage.tsx";
import {
  AREA_GROUPS, areaById, areaOf, destinations, shownPlace, tabOf, tabsOf, titleOfArea,
  type AreaId, type Facts, type Place, type TabId,
} from "./areas.ts";
import { BluetoothPage } from "./bluetoothPage.tsx";
import { DeveloperMode } from "./developerMode.tsx";
import { EnvironmentPage, type EnvironmentPageProps } from "./environmentPage.tsx";
import { GeneralPage } from "./generalPage.tsx";
import { KeyboardPage } from "./keyboardPage.tsx";
import { LanguagePage } from "./languagePage.tsx";
import { PageCommands } from "./pageCommands.tsx";
import { PasswordPage } from "./passwordPage.tsx";
import { PermissionsPage } from "./permissionsPage.tsx";
import { PowerPage } from "./powerPage.tsx";
import { SettingsPage } from "./settingsPage.tsx";
import { SoundPage } from "./soundPage.tsx";
import { TimePage } from "./timePage.tsx";
import { useAccount } from "./useAccount.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useChangePassword } from "./useChangePassword.ts";
import { useDeveloperMode } from "./useDeveloperMode.ts";
import { useSettingsWindow, type WindowState } from "./useSettingsWindow.ts";
import { useSleepTimes } from "./useSleepTimes.ts";
import type { Session } from "./useLanguageSettings.ts";
import type { Output } from "./useSoundOutput.ts";
import { WallpaperPage } from "./wallpaperPage.tsx";
import { WifiPage } from "./wifiPage.tsx";

//
// Constants.
//

const KEYMAP = defineShortcuts([Back, Forward, Find, Undo, Redo, Cut, Copy, Paste, SelectAll, CloseWindow, Quit], {
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "go.forward": STANDARD_SHORTCUTS["go.forward"],
  "edit.find": SHARED_SHORTCUTS["edit.find"],
  "edit.undo": STANDARD_SHORTCUTS["edit.undo"],
  "edit.redo": STANDARD_SHORTCUTS["edit.redo"],
  "edit.cut": STANDARD_SHORTCUTS["edit.cut"],
  "edit.copy": STANDARD_SHORTCUTS["edit.copy"],
  "edit.paste": STANDARD_SHORTCUTS["edit.paste"],
  "edit.selectAll": STANDARD_SHORTCUTS["edit.selectAll"],
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
}, {
  "go.back": STANDARD_ALTERNATES["go.back"],
  "go.forward": STANDARD_ALTERNATES["go.forward"],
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
  readonly accountsService: Pick<AccountsService, "change" | "setPassword" | "turnOnDevMode" | "turnOffDevMode">;
  readonly answersService: Pick<AnswersService, "save">;
  readonly network: Network;
  readonly bluetooth: Bluetooth;
  readonly keyboardSettings: typeof keyboard.settings;
  readonly reopeningSettings: typeof appReopening.settings;
  readonly appearanceSettings: typeof appearance.settings;
  readonly wallpaperSettings: typeof wallpaper.settings;
  /** Where the system's wallpapers are. */
  readonly wallpaperFolder: string;
  readonly localesFolder: string;
  readonly session: Session;
  readonly releaseStartupWatch?: () => void;
}

//
// Style.
//

const SidePane = tiwi(Column)`
  grow
  min-h-0
  w-full
`;

const NoResults = tiwi.text`
  px-4
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const Settings: FC<SettingsProps> = props => {
  const { saved, output, sleep, accounts, accountsService, answersService, network, bluetooth,
    keyboardSettings, reopeningSettings, environmentsService, linksService, appearanceSettings, wallpaperSettings, wallpaperFolder,
    localesFolder, session, releaseStartupWatch } = props;
  const [query, setQuery] = useState("");
  const [environmentName, setEnvironmentName] = useState<string>();
  const clearSearch = useCallback(() => setQuery(""), []);
  const pages = useSettingsWindow(saved, clearSearch);
  const registry = useCommandRegistry(KEYMAP, MENUS);
  const battery = useBatteryStatus();
  const times = useSleepTimes(sleep);
  const account = useAccount(accounts, releaseStartupWatch);
  const facts: Facts = {
    hasBattery: battery.status !== "noBattery",
    hasBatteryHealth: battery.status === "battery" && (battery.health !== undefined || battery.chargeCycles !== undefined),
    hasDevMode: account.hasDevMode,
    isAccountKnown: account.isAdministrator !== undefined,
  };
  const place = shownPlace(pages.place, facts);
  const area = areaOf(place.page);
  const mode = useDeveloperMode(accounts, accountsService, place.page === "account");
  const change = useChangePassword(accounts, accountsService, place.page === "password");
  const step = area.steps?.find(one => one.page === place.page);
  const tabs = step === undefined && place.environment === undefined ? tabsOf(area, facts) : [];
  const areaTitle = titleOfArea(area, facts);
  const areaName = String(areaTitle);
  const title: Text = step?.title ?? (place.environment !== undefined ? environmentName : undefined) ?? areaTitle;

  // The sidebar shows the areas that hold what is looked for; each leads to the first such place.
  const term = searchKey(query.trim());
  const found = destinations(facts, place.page).filter(one => one.words.some(word => searchKey(String(word)).includes(term)));
  const sections: SidebarSection[] = AREA_GROUPS.map((group, at) => ({
    id: `group-${at}`,
    isApart: at > 0,
    items: group.filter(one => found.some(result => result.area === one.id)).map(one => ({
      id: one.id,
      label: titleOfArea(one, facts),
      icon: one.icon,
      tile: one.hue,
      initials: one.isOwnAccount ? account.initials : undefined,
    })),
  }));
  const shownAreas = sections.flatMap(section => section.items);
  const openArea = (id: AreaId) => {
    const first: Place = { page: areaById(id).tabs[0]!.page };
    pages.show(term ? found.find(result => result.area === id)?.place ?? first : first);
  };
  const showTab = (id: TabId) => {
    const tab = area.tabs.find(one => one.id === id)!;
    pages.swap({ page: tab.page, part: tab.part });
  };
  const pageKey = `${area.id}/${step ? step.page : tabOf(place)}`;

  return (
    <Window title={t`Settings`} initialSize={pages.size} onClose={onClose} onResizeEnd={pages.keep}>
      <CommandWindow registry={registry}>
        <PageCommands canGoBack={pages.canGoBack} canGoForward={pages.canGoForward} onBack={pages.back} onForward={pages.forward} />
        <WindowFrame title={t`Settings`} isAppWindow layout="unified" testID="settings" header={
          <WindowHeader title={title} testID="settings-header" startButtons={<NavigationButtons testID="settings-nav" />} search={
            <SearchField findCommand={Find} value={query} variant="light" label={t`Search Settings`} placeholder={t`Search settings`}
              testID="settings-search" onChange={setQuery} onSubmit={() => {
                const first = shownAreas[0];
                if (first) {
                  openArea(first.id as AreaId);
                }
              }} />
          } />
        }>
          <SplitView testID="settings-split" onResize={(_, width) => pages.keepSidebar(width)} panes={[
            {
              id: "sidebar",
              label: t`Settings areas`,
              width: pages.sidebarWidth,
              minWidth: 160,
              maxWidth: 320,
              isSidebar: true,
              content: (
                <SidePane role="none">
                  <Sidebar label={t`Settings areas`} sections={sections} testID="settings-area"
                    selected={shownAreas.some(one => one.id === area.id) ? area.id : null}
                    onSelect={id => openArea(id as AreaId)} onPressSelected={id => openArea(id as AreaId)} />
                  {shownAreas.length === 0 && <NoResults><Tr>No settings found</Tr></NoResults>}
                </SidePane>
              ),
            },
            {
              id: "content",
              label: title,
              minWidth: 480,
              content: (
                <SettingsPage pageKey={pageKey} topKey={place.environment} label={title}
                  tabs={tabs.length > 0 ? (
                    <SegmentedControl isCrossFading label={t`Parts of ${areaName}`} value={tabOf(place)}
                      options={tabs.map(tab => ({ value: tab.id, label: tab.title }))} testID="settings-tabs" onChange={showTab} />
                  ) : undefined}>
                  {place.page === "appearance" && (
                    <AppearancePage appearanceSettings={appearanceSettings} wallpaperSettings={wallpaperSettings} />
                  )}
                  {place.page === "wallpaper" && <WallpaperPage wallpaperSettings={wallpaperSettings} folder={wallpaperFolder} />}
                  {place.page === "general" && <GeneralPage reopeningSettings={reopeningSettings} />}
                  {place.page === "battery" && (
                    <PowerPage battery={battery} times={times}
                      part={tabs.length > 0 ? tabOf(place) as "usage" | "health" | "sleep" : "all"} />
                  )}
                  {place.page === "sound" && <SoundPage output={output} />}
                  {place.page === "wifi" && <WifiPage network={network} />}
                  {place.page === "bluetooth" && <BluetoothPage bluetooth={bluetooth} />}
                  {place.page === "keyboard" && <KeyboardPage accounts={accounts} keyboardSettings={keyboardSettings} />}
                  {place.page === "language" && (
                    <LanguagePage accounts={accounts} accountsService={accountsService} keyboardSettings={keyboardSettings}
                      localesFolder={localesFolder} session={session} />
                  )}
                  {place.page === "time" && <TimePage />}
                  {place.page === "permissions" && <PermissionsPage answersService={answersService} />}
                  {place.page === "account" && (
                    <AccountPage isAdministrator={account.isAdministrator} isChecking={account.isChecking} onRetry={account.onRetry}
                      onChangePassword={() => pages.show({ page: "password" })}>
                      <DeveloperMode isOn={mode.isOn} isConfirming={mode.isConfirming} isPending={mode.isPending}
                        canChange={mode.canChange} password={mode.password} seconds={mode.seconds} result={mode.result}
                        onChange={mode.onChange} onCancel={mode.onCancel} onSubmit={mode.onSubmit} onRefresh={mode.onRefresh} />
                    </AccountPage>
                  )}
                  {place.page === "password" && (
                    <PasswordPage status={change.status} isKnownToAdministrator={change.isKnownToAdministrator}
                      password={change.password} newPassword={change.newPassword} repeat={change.repeat}
                      isPending={change.isPending} canChange={change.canChange} seconds={change.seconds}
                      result={change.result} invalid={change.invalid} onSubmit={change.onSubmit} onCancel={change.onCancel} />
                  )}
                  {place.page === "environments" && (
                    <EnvironmentPage environmentsService={environmentsService} linksService={linksService}
                      selected={place.environment} onName={setEnvironmentName}
                      onSelect={environment => pages.show({ page: "environments", environment })} />
                  )}
                </SettingsPage>
              ),
            },
          ]} />
        </WindowFrame>
      </CommandWindow>
    </Window>
  );
};
