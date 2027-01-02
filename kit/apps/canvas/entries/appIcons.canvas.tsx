// The same six apps in every place of the desktop that shows an app's icon (T2330): the launcher, the
// dock, the row of apps, the banners, the question at a first start, a table's rows and Software. Each is the
// place's own component over a fake of what it reads; nothing here draws an icon. The canvas shows the
// entries in light and in dark. The question has an entry of its own: with its six cards in the same one,
// the first visit took longer than the canvas's limit for a switch (T2462). An app with no icon among them has
// an entry with the app's page in Software (T3124).
import type { FC } from "react";
import { AppTile } from "../../../../apps/app-store/src/appTile.tsx";
import { entry } from "@rouge-kit/canvas";
import { Column, Row, Table, type TableColumn } from "@rouge-kit/components";
import { approvedIcon, approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { DockBar } from "../../../../desktop/apps/shell-dock/src/dockBar.tsx";
import { surfaceHeight } from "../../../../desktop/apps/shell-dock/src/dockGeometry.ts";
import type { DockApp } from "../../../../desktop/apps/shell-dock/src/dockRow.ts";
import { useDockApps } from "../../../../desktop/apps/shell-dock/src/useDockApps.ts";
import { useDockFolders } from "../../../../desktop/apps/shell-dock/src/useDockFolders.ts";
import { LauncherPanel } from "../../../../desktop/apps/shell-launcher/src/launcherPanel.tsx";
import { useAppCommands } from "../../../../desktop/apps/shell-launcher/src/useAppCommands.ts";
import { useIconsAhead } from "../../../../desktop/apps/shell-launcher/src/useIconsAhead.ts";
import { useLauncherApps } from "../../../../desktop/apps/shell-launcher/src/useLauncherApps.ts";
import { NoticeBanner } from "../../../../desktop/apps/shell-notices/src/noticeBanner.tsx";
import { noticeView } from "../../../../desktop/apps/shell-notices/src/noticeView.ts";
import { QuestionCard } from "../../../../desktop/apps/shell-questions/src/questionCard.tsx";
import { useQuestionIcon } from "../../../../desktop/apps/shell-questions/src/useQuestionIcon.ts";
import { SwitcherRow } from "../../../../desktop/apps/shell-switcher/src/switcherRow.tsx";
import type { SwitchItem } from "../../../../desktop/apps/shell-switcher/src/switchItems.ts";
import { WallpaperField } from "../../prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../prototypes/materials/wallpaper-tint.ts";

//
// Types.
//

interface AppRow {
  readonly name: ApprovedApp;
  readonly memory: string;
}

//
// Constants.
//

const APPS: readonly ApprovedApp[] = ["Files", "Browser", "Mail", "Notes", "Music", "Terminal"];
const MEMORY = ["182 MB", "640 MB", "214 MB", "96 MB", "128 MB", "54 MB"];
const idOf = (name: string) => `com.rougeos.${name}`;
const NAMES: ReadonlyMap<string, string> = new Map(APPS.map(name => [idOf(name), name]));
const ICONS = new Map(APPS.map(name => [idOf(name), approvedIconFile(name)]));
const NOW = new Date(2026, 0, 15, 12, 0).getTime();

/** The sample app of Software's that has no icon, among the six. */
const WITH_NO_ICON: readonly string[] = [...APPS.slice(0, 3), "Spanner", ...APPS.slice(3)];
const DESK = { w: 1344, h: 784 };

const dockApp = (name: string): DockApp => ({
  id: idOf(name), name, icon: ICONS.get(idOf(name)), condition: "running", isKept: true, isSystem: true, isInFront: false, state: undefined, windows: [],
});
const switchItem = (name: string): SwitchItem => ({ key: name, name, icon: ICONS.get(idOf(name)), isStuck: false, isAsking: false });
const BANNERS = APPS.map((name, i) => noticeView({
  id: i + 1, kind: null, app: idOf(name), appKey: "", title: name, body: "A notice of this app.", data: "{}",
  posted: new Date(2026, 0, 15, 9, 30).getTime(), isSeen: 0,
}, NAMES, ICONS, NOW));
const ROWS: readonly AppRow[] = APPS.map((name, i) => ({ name, memory: MEMORY[i]! }));
const COLUMNS: TableColumn<AppRow>[] = [
  { id: "name", title: "Name", value: row => row.name, app: row => ({ icon: approvedIconFile(row.name) }) },
  { id: "memory", title: "Memory", value: row => row.memory, width: 90, isNumeric: true },
];

const nothing = () => {};

const fakesOf = (names: readonly string[]) => [
  ...approvedIconFakes(),
  fake(useLauncherApps, () => ({ apps: names.map(name => ({ id: idOf(name), name, icon: ICONS.get(idOf(name)) })), failed: undefined, start: nothing })),
  fake(useAppCommands, () => ({ front: undefined, desktopCommands: [], run: nothing })),
  fake(useIconsAhead, nothing),
  fake(useDockApps, () => ({ apps: names.map(dockApp), minimized: [], movingApp: undefined, onLauncher: nothing, onPress: nothing, onAsk: nothing, onBring: nothing, onMove: nothing, onKeep: nothing, onDismiss: nothing, onQuit: nothing, onForceQuit: nothing })),
  fake(useDockFolders, () => ({ folders: [], onOpenItem: nothing, onOpenFolder: nothing, onView: nothing, onRemove: nothing })),
  fake(useQuestionIcon, id => ({ icon: ICONS.get(id) })),
];
const FAKES = fakesOf(APPS);
const NO_ICON_FAKES = fakesOf(WITH_NO_ICON);

//
// Style.
//

const Sheet = tiwi(Row)`
  items-start
  gap-4
  p-6
  bg-surface-2
`;

const Place = tiwi(Column)`
  items-start
  gap-2
`;

const Name = tiwi.text`
  text-sm
  font-semibold
  text-secondary
`;

const Dock = tiwi.view`
  relative
  overflow-hidden
`;

const Panels = tiwi(Row)`
  absolute
  inset-0
  items-center
`;

const Foot = tiwi.view`
  absolute
  inset-x-0
  bottom-0
`;

const Grid = tiwi(Row)`
  flex-wrap
  items-start
  gap-4
  w-[784px]
`;

const Store = tiwi(Column)`
  gap-2
  w-[300px]
`;

const Rows = tiwi.view`
  flex
  flex-col
  w-[360px]
  h-[190px]
  bg-surface-1
`;

//
// Component.
//

const Places: FC = () => (
  <Fakes fakes={FAKES}>
    <Sheet>
      <Column className="gap-6">
        <Place>
          <Name>Launcher</Name>
          <LauncherPanel testID="launcher" onClose={nothing} />
        </Place>
        <Place>
          <Name>A table's rows</Name>
          <Rows role="none">
            <Table className="grow" testID="rows" label="Apps" rows={ROWS} rowKey={row => row.name} columns={COLUMNS} />
          </Rows>
        </Place>
      </Column>
      <Column className="gap-6">
        <Place>
          <Name>Row of apps</Name>
          <SwitcherRow items={APPS.map(switchItem)} selected={1} width={784} testID="switcher" onPick={nothing} />
        </Place>
        <Place>
          <Name>Dock</Name>
          <Dock role="none" style={{ w: 784, h: surfaceHeight("regular") }}>
            <DockBar size="regular" isHiding={false} testID="dock" onHide={nothing} />
          </Dock>
        </Place>
      </Column>
      <Column className="gap-6">
        <Place>
          <Name>Banners</Name>
          {BANNERS.map(view => <NoticeBanner key={view.id} notice={view} hasKeyboard={false} testID={`banner-${view.id}`} onOpen={nothing} onExpire={nothing} onClear={nothing} />)}
        </Place>
        <Place>
          <Name>Software</Name>
          <Store role="none">
            {APPS.map(name => (
              <AppTile key={name} app={{ id: idOf(name), name, summary: "An app of this system", category: 0, icon: approvedIcon(name) }} onPress={nothing} />
            ))}
          </Store>
        </Place>
      </Column>
    </Sheet>
  </Fakes>
);

const Elsewhere: FC = () => (
  <Fakes fakes={NO_ICON_FAKES}>
    <Dock role="none" style={DESK}>
      <WallpaperField wallpaper={WALLPAPERS.warm} w={DESK.w} h={DESK.h} />
      <Panels role="none">
        <LauncherPanel testID="elsewhere-launcher" onClose={nothing} />
        <SwitcherRow items={WITH_NO_ICON.map(switchItem)} selected={3} width={640} testID="elsewhere-switcher" onPick={nothing} />
      </Panels>
      <Foot role="none" style={{ h: surfaceHeight("regular") }}>
        <DockBar size="regular" isHiding={false} testID="elsewhere-dock" onHide={nothing} />
      </Foot>
    </Dock>
  </Fakes>
);

const Asked: FC = () => (
  <Fakes fakes={FAKES}>
    <Sheet>
      <Grid>
        {APPS.map(name => (
          <QuestionCard
            key={name}
            view={{
              question: { number: name, kind: "first", id: idOf(name), name, nameFrom: "source", source: "Rouge", maker: "ours", risks: [], isRunning: false, permissions: [] },
              isAsked: false, isSaid: false, reached: 0, isDefault: false, allowed: new Set(), isFailed: false, drawing: 1,
            }}
            onChange={nothing}
            onAnswer={nothing}
            onRefuse={nothing}
            onClose={nothing}
            onMove={nothing}
          />
        ))}
      </Grid>
    </Sheet>
  </Fakes>
);

//
// Entries.
//

export const SixApps = entry("Six apps in every place", () => <Places />, { group: "Desktop/App icons", size: "content" });

export const SixAppsAsked = entry("Six apps: the question at a first start", () => <Asked />, { group: "Desktop/App icons", size: "content" });

/** Software's tile for an app whose catalog has no picture, beside one that has. */
export const NoIcon = entry("Software: an app with no icon", () => (
  <Fakes fakes={FAKES}>
    <Sheet>
      <Store role="none">
        <AppTile app={{ id: idOf("Files"), name: "Files", summary: "An app of this system", category: 0, icon: approvedIcon("Files") }} onPress={nothing} />
        <AppTile app={{ id: "org.example.Chess", name: "Chess", summary: "Play a game", category: 0 }} onPress={nothing} />
      </Store>
    </Sheet>
  </Fakes>
), { group: "Desktop/App icons", size: "content" });

/** What the plain tile of an app with no icon changes outside Software: the launcher, the row of apps and the dock. */
export const NoIconElsewhere = entry("App page: an app without an icon, elsewhere", () => <Elsewhere />, { group: "Apps/Software", size: "content" });
