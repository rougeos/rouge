// Notifications and controls on black under test (test/behaviour.py, on_black_checks; T225): the
// desktop with the black bar, Files in front and Messages behind it reaching under the crop, the
// clock opening the column on the black, with the proposed motion (CROP_MOTION). The checks see
// that the focus moves into the column when the keyboard opens it and back to the clock on
// Escape, the roles and names, clearing, that a press anywhere on the cropped desktop closes the
// column and reaches nothing under it, that the column is the bar's black in both appearances,
// and that the edge eases into rest. The Control Center (T203, stage two): its item before the
// clock opens the same column with the focus in the tiles; a tile toggles in one press; a chevron
// opens its detail in the column and the way back returns; the bars move with the arrows.
import { useEffect, useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import { CROP_MOTION, Desktop } from "../../desktop/desktop.tsx";
import { NotificationCenter } from "../../desktop/notificationCenter.tsx";
import { QuickControls } from "../../desktop/quickControls.tsx";
import { IN_CENTER, type Notice, type NoticeSource } from "../../desktop/notifications.ts";
import { barFrame, type BarMetrics } from "../../desktop/screen-corners.ts";
import { FIXTURE as FILES, NOW } from "../../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../../messages/fixture.ts";

//
// Constants.
//

const W = 1440;
const H = 900;
const PANEL = 360;
const BAR: BarMetrics = { w: W, h: 28, pad: 16, firstH: 18, lastH: 18 };
const FRAME = barFrame("r16", "black", BAR)!;
const noop = () => undefined;

//
// Style.
//

const Screen = tiwi.view`
  w-full
  h-full
`;

//
// Component.
//

const App: FC = () => {
  const [isOpen, setIsOpen] = useState(false);
  const [opener, setOpener] = useState<"clock" | "controls">("clock");
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  const [notices, setNotices] = useState<Notice[]>([...IN_CENTER]);
  const [openSources, setOpenSources] = useState<NoticeSource[]>([]);
  const clockRef = useRef<HostNode | null>(null);
  const panelRef = useRef<HostNode | null>(null);
  const controlCenterRef = useRef<HostNode | null>(null);
  const tilesRef = useRef<HostNode | null>(null);
  // The column's content comes in a moment after it opens (its blur fade): the focus moves then.
  const [revealed, setRevealed] = useState(0);
  useEffect(() => {
    const target = opener === "controls" ? tilesRef.current : panelRef.current;
    if (isOpen && target) native.focus(target);
  }, [isOpen, opener, revealed]);
  const close = () => {
    setIsOpen(false);
    const back = opener === "controls" ? controlCenterRef.current : clockRef.current;
    if (back) native.focus(back);
  };
  const press = (by: "clock" | "controls") => (isOpen && opener === by ? close() : (setOpener(by), setIsOpen(true)));

  const panel = (
    <NotificationCenter
      design="column"
      isControlsFirst
      notices={notices}
      openSources={openSources}
      isDoNotDisturb={isDoNotDisturb}
      noticeControls="always"
      noticeLook="under-app"
      quickControls={<QuickControls layout="pairs" sliderLook="overlay" isDoNotDisturb={isDoNotDisturb} tilesRef={tilesRef} testID="ob-cc" onDoNotDisturb={setIsDoNotDisturb} />}
      height={H - FRAME.h}
      testID="ob-panel"
      focusRef={panelRef}
      onEscape={close}
      onOpen={id => setNotices(ns => ns.filter(n => n.id !== id))}
      onClear={id => setNotices(ns => ns.filter(n => n.id !== id))}
      onClearGroup={source => setNotices(ns => ns.filter(n => n.source !== source))}
      onClearAll={() => setNotices([])}
      onToggleGroup={source => setOpenSources(os => (os.includes(source) ? os.filter(s => s !== source) : [...os, source]))}
      onDoNotDisturb={setIsDoNotDisturb}
      onAction={noop}
    />
  );

  return (
    <Screen>
      <Desktop
        layout="bar-and-dock"
        initialFocus="files"
        barFrame={FRAME}
        clock={{ isOpen: isOpen && opener === "clock", isDoNotDisturb, focusRef: clockRef, onPress: () => press("clock") }}
        controlCenter={{ isOpen: isOpen && opener === "controls", focusRef: controlCenterRef, onPress: () => press("controls") }}
        crop={{ width: PANEL, isOpen, screenWidth: W, screenHeight: H, edgeRadius: 16, motion: CROP_MOTION, isDockRecentered: false, panel, onReveal: () => setRevealed(n => n + 1), onDesktopPress: () => setIsOpen(false) }}
        testID="ob"
      />
    </Screen>
  );
};

fixtureDb(`${FILES}\n${MESSAGES}`).then(db => {
  setDb(db);
  render(
    <StageContext.Provider value={{ now: toDate(NOW), db }}>
      <App />
    </StageContext.Provider>,
  );
});
