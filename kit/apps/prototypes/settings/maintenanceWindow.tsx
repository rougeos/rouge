// The Settings window on Maintenance, with the Updates tab drawn over every state of an update
// (T3233): the prototype's own frame, sidebar, tabs and page (settings.tsx), so that the approved
// page stays as it is beside it. Only the two tabs answer.
import { useState, type FC } from "react";
import { Back, CommandWindow, defineShortcuts, Forward, STANDARD_SHORTCUTS, useCommandRegistry } from "@rouge-kit/commands";
import { NavigationButtons, SearchField, SegmentedControl, Sidebar, SplitView, WindowFrame, WindowHeader } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { RoomPage } from "./roomPage.tsx";
import { SettingsPage } from "./settingsPage.tsx";
import { strings } from "./strings.ts";
import { areasOf, pagePartsOf, STRUCTURES, tabsOf } from "./structures.ts";
import { UpdatesPage } from "./updatesPage.tsx";
import { useSettingValues } from "./useSettingValues.ts";
import { useSystem } from "./useSystem.ts";

//
// Constants.
//

const KEYMAP = defineShortcuts([Back, Forward], {
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "go.forward": STANDARD_SHORTCUTS["go.forward"],
});

const STRUCTURE = STRUCTURES.rooms;
const AREA = areasOf(STRUCTURE).find((a) => a.id === "updates")!;
const SYSTEM_PAGE = { ...AREA, id: "about", blocks: pagePartsOf(AREA, "about").map((b) => ({ ...b, show: "full" as const })) };

//
// Props.
//

interface MaintenanceWindowProps {
  readonly width: number;
  readonly height: number;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi.view`
  relative
  flex
  flex-col
  grow
  min-h-0
  w-full
  overflow-hidden
`;

//
// Component.
//

export const MaintenanceWindow: FC<MaintenanceWindowProps> = props => {
  const { width, height, testID } = props;
  const system = useSystem();
  const registry = useCommandRegistry(KEYMAP);
  const { values, setValue } = useSettingValues();
  const [tab, setTab] = useState("updates");

  return (
    <CommandWindow registry={registry}>
      <WindowFrame title={strings.appName} isAppWindow={false} width={width} height={height} layout="unified" testID={testID} header={
        <WindowHeader title={AREA.title} startButtons={<NavigationButtons testID={`${testID}-nav`} />} testID={`${testID}-header`}
          search={<SearchField value="" placeholder={strings.searchPlaceholder} label={strings.search} variant="light" testID={`${testID}-search`} onChange={() => {}} />} />
      }>
        <SplitView testID={`${testID}-split`} panes={[
          {
            id: "sidebar",
            label: strings.areas,
            width: 200,
            minWidth: 160,
            maxWidth: 320,
            isSidebar: true,
            content: (
              <Sidebar label={strings.areas} selected={AREA.id} testID={`${testID}-area`} onSelect={() => {}} sections={STRUCTURE.groups.map((group, g) => ({
                id: `group-${g}`,
                isApart: g > 0,
                items: group.areas.map((a) => ({ id: a.id, label: a.title, icon: a.icon, tile: a.hue, initials: a.isOwnAccount ? system.userInitials : undefined })),
              }))} />
            ),
          },
          {
            id: "content",
            label: AREA.title,
            minWidth: 480,
            content: (
              <Page role="none">
                <SettingsPage pageKey={tab} testID={testID} keysRef={undefined} initialScroll={undefined} onKeyDown={() => {}} tabs={
                  <SegmentedControl isCrossFading label={strings.parts(AREA.title)} options={tabsOf(AREA).map((b) => ({ value: b.thing, label: b.tab ?? (b.thing === "updates" ? "Updates" : "System") }))} value={tab} testID={`${testID}-tabs`} onChange={setTab} />
                }>
                  {tab === "updates" ? <UpdatesPage testID={`${testID}-page`} /> : (
                    <RoomPage area={SYSTEM_PAGE} values={values} markedId={undefined} testID={`${testID}-system`} onChange={setValue} onOpenThing={() => {}} onOpenApp={() => {}} />
                  )}
                </SettingsPage>
              </Page>
            ),
          },
        ]} />
      </WindowFrame>
    </CommandWindow>
  );
};
