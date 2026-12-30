// A design to choose from (T2794): three ways to say that an app ended before it showed a window.
// The banner, the dialog and the dock are the ones that ship; the card over the dock and what stands
// behind "Details" are only drawn here. The app, its icon and its report are made up.
import type { FC, ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Column, Dialog, Preview, Row } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { DockBar } from "../../shell-dock/src/dockBar.tsx";
import { surfaceHeight } from "../../shell-dock/src/dockGeometry.ts";
import type { DockApp, DockCondition } from "../../shell-dock/src/dockRow.ts";
import { useDockApps } from "../../shell-dock/src/useDockApps.ts";
import { useDockFolders } from "../../shell-dock/src/useDockFolders.ts";
import { NoticeCard, type NoticeCardControls } from "./noticeCard.tsx";
import { NoticeTile } from "./noticeTile.tsx";

//
// Constants.
//

const NAME = "Block World";

// A made-up maker's icon: a green block over brown ones, on a rounded square.
const SIDE = 128;
const pixels = () => {
  const rgba = new Uint8Array(SIDE * SIDE * 4);
  for (let y = 0; y < SIDE; y++) {
    for (let x = 0; x < SIDE; x++) {
      const dx = Math.max(28 - x, x - (SIDE - 29), 0), dy = Math.max(28 - y, y - (SIDE - 29), 0);
      const dark = (Math.floor(x / 32) + Math.floor(y / 32)) % 2 === 0;
      const [r, g, b] = y < 48 ? (dark ? [92, 170, 74] : [112, 190, 88]) : dark ? [134, 96, 67] : [156, 114, 80];
      rgba.set([r!, g!, b!, dx * dx + dy * dy <= 28 * 28 ? 255 : 0], (y * SIDE + x) * 4);
    }
  }
  return { width: SIDE, height: SIDE, rgba };
};
const ICON: AppIconFile = { folder: "/made-up", file: "block-world", stamp: "1" };
const ICONS = { "block-world": pixels() };

const ACTIONS = [{ id: "again", label: "Try Again" }, { id: "details", label: "Details" }];

const ours = (name: ApprovedApp, condition: DockCondition = "closed"): DockApp => ({
  id: `com.rougeos.${name}`, name, icon: approvedIconFile(name), condition, isKept: true, isSystem: true, isInFront: false, state: undefined, windows: [],
});
const DOCK: readonly DockApp[] = [ours("Files", "running"), ours("Browser"), ours("Settings"), { ...ours("Files", "unopened"), id: "org.example.BlockWorld", name: NAME, icon: ICON, isKept: false, isSystem: false }];

const DOCK_WIDTH = 480;

//
// Props.
//

interface PanelProps {
  readonly title: string;
  readonly note: string;
  readonly children: ReactNode;
}

interface BannerProps {
  readonly controls: NoticeCardControls;
}

//
// Style.
//

const Layout = tiwi(Row)`
  flex-wrap
  w-[1064px]
  gap-4
`;

const Panel = tiwi(Column)`
  w-[524px]
  gap-2
`;

const Heading = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Screen = tiwi(Column)`
  relative
  h-[420px]
  items-center
  justify-center
  gap-3
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Caption = tiwi.text`
  text-xs
  text-white
`;

const Surface = tiwi.view`
  relative
  w-[500px]
  h-[360px]
`;

const Bottom = tiwi.view`
  absolute
  bottom-0
`;

const Card = tiwi(Column)`
  absolute
  w-[252px]
  gap-2
  p-3
  rounded-2xl
  corner-continuous
  bg-chrome
  translucent:bg-material
  text-primary
  border-hairline
  border-line-1
  shadow-menu
`;

const CardTitle = tiwi.text`
  text-[13px]
  leading-[17px]
  font-semibold
  whitespace-normal
`;

const Actions = tiwi(Row)`
  justify-end
  gap-1.5
`;

const Report = tiwi.text`
  font-mono
  text-[11px]
  leading-[15px]
  text-secondary
  whitespace-normal
  p-2
  rounded-lg
  bg-fill-1
`;

//
// Component.
//

const noop = () => {};

const Shown: FC<PanelProps> = props => {
  const { title, note, children } = props;

  return (
    <Panel role="none">
      <Heading>{title}</Heading>
      <Note>{note}</Note>
      <Screen role="none">{children}</Screen>
    </Panel>
  );
};

const Banner: FC<BannerProps> = props => {
  const { controls } = props;

  return (
    <NoticeCard
      appName={NAME}
      title={`${NAME} couldn’t open`}
      body="It closed before showing a window."
      time="9:41 AM"
      tile={<NoticeTile kind="app" icon={ICON} isCritical={false} />}
      actions={ACTIONS}
      place="banner"
      controls={controls}
      isAnnounced={false}
      isCritical={false}
      isUnread={false}
      testID={`start-fails-${controls}`}
      onOpen={noop}
      onClose={noop}
      onAction={noop}
    />
  );
};

const Compare: FC = () => (
  <Fakes
    fakes={[
      ...approvedIconFakes(ICONS),
      fake(useDockApps, () => ({ apps: DOCK, minimized: [], movingApp: undefined, onLauncher: noop, onPress: noop, onAsk: noop, onBring: noop, onMove: noop, onKeep: noop, onDismiss: noop, onQuit: noop, onForceQuit: noop })),
      fake(useDockFolders, () => ({ folders: [], onOpenItem: noop, onOpenFolder: noop, onView: noop, onRemove: noop })),
    ]}
  >
    <Layout role="none">
      <Shown title="A. A notification (recommended)" note="Comes at the top of the screen and stays in the list behind the clock. It takes nothing away from what you are doing.">
        <Caption>As it arrives</Caption>
        <Banner controls="hover" />
        <Caption>With the pointer over it</Caption>
        <Banner controls="shown" />
      </Shown>
      <Shown title="B. A dialog" note="In the middle of the screen, until you answer it. Impossible to miss, and in the way.">
        <Preview>
          <Surface role="none">
            <Dialog title="This App Couldn’t Open" description={`“${NAME}” closed before showing a window.`} confirmLabel="Try Again" cancelLabel="Close" alternate={{ label: "Details", onPress: noop }} hasOwnSurface isUnasked onConfirm={noop} onCancel={noop} />
          </Surface>
        </Preview>
      </Shown>
      <Shown title="C. In the dock" note="The red mark that the dock already has, with a card over the icon. Easy to miss with the dock hidden.">
        <Bottom role="none" style={{ w: DOCK_WIDTH, h: surfaceHeight("regular") }}>
          <DockBar size="regular" isHiding={false} areFoldersOpen={false} testID="dock" onHide={noop} />
        </Bottom>
        <Card role="group" style={{ abs: [246, 220] }}>
          <CardTitle>{NAME} couldn’t open</CardTitle>
          <Actions role="none">
            <Button size="small" onPress={noop}>Details</Button>
            <Button size="small" variant="primary" onPress={noop}>Try Again</Button>
          </Actions>
        </Card>
      </Shown>
      <Shown title="Behind “Details”, in any of the three" note="For someone who helps: what the app itself said as it ended, to copy. This part does not exist yet.">
        <Preview>
          <Surface role="none">
            <Dialog title="What the App Reported" confirmLabel="Done" cancelLabel="Copy" isWide hasOwnSurface onConfirm={noop} onCancel={noop}>
              <Report>{"Starting game\nLooking for a graphics display…\nError: no display available (X11)\nCould not start. Closing."}</Report>
            </Dialog>
          </Surface>
        </Preview>
      </Shown>
    </Layout>
  </Fakes>
);

//
// Entries.
//

export const StartFails = entry("App that ends at its start: compare", () => <Compare />, { group: "Desktop/Notices", padding: 24, background: "sunken" as const, size: [1112, 1040] });
