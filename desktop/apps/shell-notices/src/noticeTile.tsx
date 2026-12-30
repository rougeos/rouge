// The 32 pt tile at a notice's start: the app's icon, or the desktop's own glyph for what it says,
// on red where the notice is critical.
import type { FC } from "react";
import { AppIcon, Icon } from "@rouge-kit/components";
import { alertTriangle, appWindow, batteryExclamationPoint, batteryLow, hardDrive, rotateCcwClock, wifiOff, type Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import type { NoticeView } from "./noticeView.ts";

//
// Constants.
//

const SIDE = 32;
const GLYPHS: Readonly<Record<NoticeView["kind"], IconData>> = {
  app: appWindow,
  appQuit: appWindow,
  changesLost: alertTriangle,
  spaceLow: hardDrive,
  spaceOut: hardDrive,
  battery: batteryLow,
  batteryOut: batteryExclamationPoint,
  joinFailed: wifiOff,
  appsLeft: rotateCcwClock,
  disk: hardDrive,
};

//
// Props.
//

interface NoticeTileProps {
  readonly kind: NoticeView["kind"];
  /** The app's, where the notice is about one that has an icon. */
  readonly icon: AppIconFile | undefined;
  readonly isCritical: boolean;
}

//
// Style.
//

const Tile = tiwi.view`
  shrink-0
  items-center
  justify-center
  size-8
  rounded-lg
  corner-continuous
  text-white

  ${{
    critical: `
      bg-danger
    `,
    plain: `
      bg-[#6b7280]
    `,
  }}
`;

//
// Component.
//

export const NoticeTile: FC<NoticeTileProps> = props => {
  const { kind, icon, isCritical } = props;
  // An app that has no icon, or whose notice names none, has the sign of an app's: the control's own.
  // A critical notice keeps its red tile.
  return icon || (!isCritical && (kind === "app" || kind === "appQuit")) ? (
    <AppIcon icon={icon} size={SIDE} />
  ) : (
    <Tile role="none" $critical={isCritical} $plain={!isCritical}>
      <Icon icon={GLYPHS[kind]} size={18} stroke={1.75} />
    </Tile>
  );
};
