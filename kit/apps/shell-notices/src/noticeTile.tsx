// The 32 pt tile at a notice's start: the app's icon, or the desktop's own glyph for what it says,
// on red where the notice is critical.
import type { FC } from "react";
import { AppIcon, Icon } from "@rouge-kit/components";
import { alertTriangle, appWindow, batteryLow, hardDrive, rotateCcwClock, wifiOff, type Icon as IconData } from "@rouge-kit/icons";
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
  joinFailed: wifiOff,
  appsLeft: rotateCcwClock,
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
  const glyph = <Icon icon={GLYPHS[kind]} size={18} stroke={1.75} />;

  return icon ? (
    <AppIcon icon={icon} size={SIDE} standIn={<Tile role="none" $plain>{glyph}</Tile>} />
  ) : (
    <Tile role="none" $critical={isCritical} $plain={!isCritical}>{glyph}</Tile>
  );
};
