import { useState, type FC } from "react";
import {
  CloseWindow, CommandWindow, defineShortcuts, Quit, role, STANDARD_SHORTCUTS, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import {
  barMetrics, Column, Pressable, Row, SearchField, TOOLBAR_INSET, useMetrics, WindowContent, WindowFrame,
} from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Accounts, AccountsService, ServiceAddress } from "@rouge-kit/system";
import { AreaTile } from "./areaTile.tsx";
import { PasswordPage } from "./passwordPage.tsx";
import { PowerPage } from "./powerPage.tsx";
import { SoundPage } from "./soundPage.tsx";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useChangePassword } from "./useChangePassword.ts";
import { useSettingsWindow, type Area, type WindowState } from "./useSettingsWindow.ts";
import { useSleepTimes } from "./useSleepTimes.ts";
import type { Output } from "./useSoundOutput.ts";

//
// Constants.
//

const KEYMAP = defineShortcuts([CloseWindow, Quit], {
  "window.close": STANDARD_SHORTCUTS["window.close"],
  "app.quit": STANDARD_SHORTCUTS["app.quit"],
});
const MENUS: readonly MenuBarMenu[] = [
  { title: t`Settings`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
];

// The app ends with this window.
const onClose = () => {};

//
// Props.
//

export interface SettingsProps {
  readonly saved: WindowState;
  readonly output: Output;
  readonly sleep: ServiceAddress;
  readonly accounts: Accounts;
  readonly accountsService: Pick<AccountsService, "setPassword">;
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

const Header = tiwi(Row)`
  items-center
  shrink-0
  w-full
  px-3
`;

const HeaderTitle = tiwi.text`
  text-xs
  font-semibold
  text-primary
  truncate
  min-w-0
  px-1
  inactive:text-secondary
`;

const PageScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const Page = tiwi(Column)`
  gap-section
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-2
  pb-8
`;

//
// Component.
//

export const Settings: FC<SettingsProps> = props => {
  const { saved, output, sleep, accounts, accountsService } = props;
  const { size, area, open, keep } = useSettingsWindow(saved);
  const registry = useCommandRegistry(KEYMAP, MENUS);
  const bar = barMetrics(useMetrics("large").height);
  const battery = useBatteryStatus();
  const times = useSleepTimes(sleep);
  const change = useChangePassword(accounts, accountsService, area === "password");
  const [query, setQuery] = useState("");
  const hasNoBattery = battery.status === "noBattery";
  const powerTitle = hasNoBattery ? t`Power` : t`Battery`;
  const soundTitle = t`Sound`;
  const passwordTitle = t`Password`;
  const title = area === "battery" ? powerTitle : area === "sound" ? soundTitle : passwordTitle;
  const term = query.trim().toLocaleLowerCase();
  const results = ([
    { id: "battery", name: powerTitle, terms: [t`Power`, t`Battery`, t`Sleep`, t`Health`, t`Charge`] },
    { id: "sound", name: soundTitle, terms: [soundTitle, t`Output`, t`Volume`, t`Mute`] },
    { id: "password", name: passwordTitle, terms: [passwordTitle, t`Change My Password`, t`Change Password`, t`Account`, t`Sign In`] },
  ] as const).filter(entry => entry.terms.some(label => String(label).toLocaleLowerCase().includes(term)));

  function show(next: Area) {
    setQuery("");
    open(next);
  }

  return (
    <Window title={t`Settings`} initialSize={size} onClose={onClose} onResizeEnd={keep}>
      <CommandWindow registry={registry}>
        <WindowFrame title={t`Settings`} isAppWindow layout="unified" toolbar={<Row role="none" />} testID="settings">
          <Body role="none">
            <SidePane role="group" aria-label={t`Settings areas`}>
              <SearchBox role="none">
                <SearchField value={query} size="large" label={t`Search Settings`} placeholder={t`Search`} testID="settings-search"
                  onChange={setQuery} onSubmit={() => {
                    if (results[0]) {
                      show(results[0].id);
                    }
                  }} />
              </SearchBox>
              {results.map(entry => (
                <AreaRow key={entry.id} label={entry.name} isSelected={area === entry.id} $selected={area === entry.id}
                  testID={`settings-area-${entry.id}`} onPress={() => show(entry.id)}>
                  <AreaTile area={entry.id} hasNoBattery={hasNoBattery} />
                  <AreaName>{entry.name}</AreaName>
                </AreaRow>
              ))}
              {results.length === 0 && <NoResults><Tr>No settings found</Tr></NoResults>}
            </SidePane>
            <FullHeight role="none" style={{ mt: -bar.height }}>
              <WindowContent testID="settings-content">
                <Header role="none" style={{ h: 2 * (bar.lightCentre - TOOLBAR_INSET) }}>
                  <HeaderTitle role="heading" testID="settings-title">{title}</HeaderTitle>
                </Header>
                <PageScroll key={area} role="none" testID="settings-scroll">
                  <Page role="group" aria-label={title}>
                    {area === "battery" && <PowerPage battery={battery} times={times} />}
                    {area === "sound" && <SoundPage output={output} />}
                    {area === "password" && (
                      <PasswordPage status={change.status} isKnownToAdministrator={change.isKnownToAdministrator}
                        password={change.password} newPassword={change.newPassword} repeat={change.repeat}
                        isPending={change.isPending} canChange={change.canChange} seconds={change.seconds}
                        result={change.result} invalid={change.invalid} onSubmit={change.onSubmit} onCancel={change.onCancel} />
                    )}
                  </Page>
                </PageScroll>
              </WindowContent>
            </FullHeight>
          </Body>
        </WindowFrame>
      </CommandWindow>
    </Window>
  );
};
