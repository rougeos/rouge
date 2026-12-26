// Notifications and controls on black under test (test/behaviour.py, on_black_checks; T225): the
// desktop with the black bar, Files in front and Messages behind it reaching under the crop, the
// clock opening the column on the black, with the standard motion. The checks see
// that the focus moves to the first tile when the keyboard opens it and back to the clock on
// Escape, the roles and names, that a notice's controls show under the pointer and with the
// keyboard only and move nothing, clearing, that a press anywhere on the cropped desktop closes
// the column and reaches nothing under it, that the column is the bar's black in both appearances,
// that the edge eases into rest, and that what the column holds and its notices come and go on the
// standard motion. The Control Center (T203, stage two): a tile toggles in one press; a chevron
// opens its setting's menu and Escape returns to it; the bars move with the arrows. A banner,
// posted by the check, comes and goes in its place.
import { useEffect, useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { setDb } from "@rouge-kit/live-query";
import { StageContext, fixtureDb, toDate } from "@rouge-kit/canvas";
import { Pressable } from "@rouge-kit/components";
import { Desktop } from "../../desktop/desktop.tsx";
import { NotificationBanner } from "../../desktop/notificationBanner.tsx";
import { NotificationBanners } from "../../desktop/notificationBanners.tsx";
import { NotificationCenter } from "../../desktop/notificationCenter.tsx";
import { QuickControls } from "../../desktop/quickControls.tsx";
import { IN_CENTER, NOTICES, type Notice, type NoticeSource } from "../../desktop/notifications.ts";
import { barFrame, type BarMetrics } from "../../desktop/screen-corners.ts";
import { FIXTURE as FILES, NOW } from "../../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../../messages/fixture.ts";

//
// Constants.
//

const W = 1440;
const H = 900;
const PANEL = 392;
const BAR: BarMetrics = { w: W, h: 28, pad: 16, firstH: 18, lastH: 18 };
const FRAME = barFrame("r16", "black", BAR)!;
const noop = () => undefined;

//
// Style.
//

const Screen = tiwi.view`
  relative
  w-full
  h-full
`;

// Stands in for an app that sends a notice: pressed by the check, never by the pointer.
const Post = tiwi(Pressable)`
  absolute
  bottom-0
  start-0
  size-1
`;

//
// Component.
//

const App: FC = () => {
  const [isOpen, setIsOpen] = useState(false);
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  const [notices, setNotices] = useState<Notice[]>([...IN_CENTER]);
  const [hasBanner, setHasBanner] = useState(false);
  const [openSources, setOpenSources] = useState<NoticeSource[]>([]);
  const bannerRef = useRef<HostNode | null>(null);
  const clockRef = useRef<HostNode | null>(null);
  const panelRef = useRef<HostNode | null>(null);
  const tilesRef = useRef<HostNode | null>(null);
  // The column's content is there once it has come in: the focus moves then.
  const [revealed, setRevealed] = useState(0);
  useEffect(() => {
    if (isOpen && tilesRef.current) native.focus(tilesRef.current);
  }, [isOpen, revealed]);
  // Into the column only when it is empty, so that the notices the checks count stay as they are.
  const post = () => {
    setHasBanner(true);
    setNotices(ns => (ns.length ? ns : [NOTICES.message]));
  };
  const close = () => {
    setIsOpen(false);
    if (clockRef.current) native.focus(clockRef.current);
  };

  const panel = (
    <NotificationCenter
      design="column"
      notices={notices}
      openSources={openSources}
      isDoNotDisturb={isDoNotDisturb}
      noticeControls="hover"
      quickControls={<QuickControls isDoNotDisturb={isDoNotDisturb} tilesRef={tilesRef} testID="ob-cc" onDoNotDisturb={setIsDoNotDisturb} />}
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
        clock={{ isOpen, isDoNotDisturb, hasControls: true, focusRef: clockRef, onPress: () => (isOpen ? close() : setIsOpen(true)) }}
        crop={{ width: PANEL, isOpen, screenWidth: W, screenHeight: H, panel, onReveal: () => setRevealed(n => n + 1), onDesktopPress: () => setIsOpen(false) }}
        testID="ob"
      />
      <NotificationBanners>
        {hasBanner ? (
          <NotificationBanner bannerKey="ob" notice={NOTICES.message} controls="hover" motion="both" time={60000} focusRef={bannerRef} onExpire={noop} onOpen={() => setHasBanner(false)} onClose={() => setHasBanner(false)} onAction={noop} />
        ) : undefined}
      </NotificationBanners>
      <Post label="Post a notice" testID="ob-post" onPress={post} />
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
