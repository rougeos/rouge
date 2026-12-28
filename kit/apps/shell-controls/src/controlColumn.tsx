// What the column holds (design/notifications.md, section 15): the tiles, two a row, then the
// bars, then the notices, in one scroll the column's whole height. A tile or a bar without its
// service is not there.
//
// The keyboard: the focus goes to the first tile as the column opens; the tiles are one stop of Tab
// and the arrows move among them; Escape gives the column back.
import { useCallback, useEffect, useRef, type FC } from "react";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { NoticeList } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { AccessibilityTile } from "./accessibilityTile.tsx";
import { BatteryTile } from "./batteryTile.tsx";
import { BluetoothTile } from "./bluetoothTile.tsx";
import { BrightnessBar } from "./brightnessBar.tsx";
import { DarkModeTile } from "./darkModeTile.tsx";
import { DoNotDisturbTile } from "./doNotDisturbTile.tsx";
import { KeepAwakeTile } from "./keepAwakeTile.tsx";
import { SoundTile } from "./soundTile.tsx";
import { VolumeBar } from "./volumeBar.tsx";
import { WifiTile } from "./wifiTile.tsx";

//
// Constants.
//

const KEYS = ["Escape"];

//
// Props.
//

interface ControlColumnProps {
  /** The focus goes to the first tile as the column appears. */
  readonly isTakingFocus: boolean;
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Style.
//

const Scroller = tiwi.scroll`
  h-full
  scroll-fade
  bounce-always-y
`;

const Layout = tiwi(Column)`
  gap-2
  px-4
  pt-3
  pb-4
  text-primary
`;

const Tiles = tiwi(Row)`
  flex-wrap
  gap-2
`;

const Bars = tiwi(Column)`
  gap-2
  pt-1
`;

//
// Component.
//

export const ControlColumn: FC<ControlColumnProps> = props => {
  const { isTakingFocus, testID, onClose } = props;
  // The first tile there is: they attach in the order they are drawn.
  const first = useRef<HostNode | null>(null);
  const takeFirst = useCallback((node: HostNode | null) => {
    first.current ??= node;
  }, []);
  useEffect(() => {
    if (isTakingFocus) {
      if (first.current) {
        native.focus(first.current);
      }
    }
  }, []);
  const onKey = (e: KeyDownEvent) => {
    if (e.key === "Escape") {
      onClose();
    }
  };

  return (
    <Scroller>
      <Layout role="dialog" aria-label={t`Controls and Notifications`} keys={KEYS} testID={testID} onKeyDown={onKey}>
        <Tiles role="group" aria-label={t`Quick Controls`} focusGroup testID={`${testID}-tiles`}>
          <WifiTile toggleRef={takeFirst} testID={`${testID}-wifi`} />
          <BluetoothTile toggleRef={takeFirst} testID={`${testID}-bluetooth`} />
          <DoNotDisturbTile toggleRef={takeFirst} testID={`${testID}-do-not-disturb`} />
          <AccessibilityTile toggleRef={takeFirst} testID={`${testID}-accessibility`} />
          <BatteryTile testID={`${testID}-battery`} />
          <DarkModeTile toggleRef={takeFirst} testID={`${testID}-dark`} />
          <KeepAwakeTile toggleRef={takeFirst} testID={`${testID}-keep-awake`} />
          <SoundTile toggleRef={takeFirst} testID={`${testID}-sound`} />
        </Tiles>
        <Bars role="none">
          <BrightnessBar testID={`${testID}-brightness`} />
          <VolumeBar testID={`${testID}-volume`} />
        </Bars>
        <NoticeList testID={`${testID}-notices`} onOpened={onClose} />
      </Layout>
    </Scroller>
  );
};
