// The desktop as it looks today, with the four ways to the report (T1902) and the report itself, a
// window among the desktop's windows that is moved by its title bar. The launcher's panel is the desktop's own over made-up apps; the notice is the
// desktop's own card. Control-Command-/ (Control-/ away from the Mac) is the key.
import { useEffect, useRef, useState, type FC } from "react";
import { Draggable, Icon, IconButton, Menu, Pressable, WindowChromeContext } from "@rouge-kit/components";
import { command, CommandWindow, defineShortcuts, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { asterisk, layoutGrid } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { fake, Fakes, native, within, type DragPlace, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { LauncherPanel } from "../../../../desktop/apps/shell-launcher/src/launcherPanel.tsx";
import { useAppCommands } from "../../../../desktop/apps/shell-launcher/src/useAppCommands.ts";
import { useIconsAhead } from "../../../../desktop/apps/shell-launcher/src/useIconsAhead.ts";
import { useLauncherApps, type LauncherApp } from "../../../../desktop/apps/shell-launcher/src/useLauncherApps.ts";
import { NoticeCard } from "../../../../desktop/apps/shell-notices/src/noticeCard.tsx";
import { NoticeTile } from "../../../../desktop/apps/shell-notices/src/noticeTile.tsx";
import { Desktop } from "../desktop/desktop.tsx";
import { barFrame } from "../desktop/screen-corners.ts";
import { REPORT_HEIGHT, REPORT_WIDTH, ReportWindow } from "./reportWindow.tsx";
import { useReport } from "./useReport.ts";

//
// Types.
//

export type DeskShown = "nothing" | "report" | "launcher" | "menu" | "notice";

//
// Constants.
//

// The black bar as the desktop's prototype measures it (desktop.canvas.tsx, DESKTOP_BAR).
const BAR = barFrame("r10", "black", { w: 1440, h: 28, pad: 16, firstH: 18, lastH: 18 });

const ReportFeedback = command("system.reportFeedback", { title: "Report Feedback" });
const KEYS = defineShortcuts([ReportFeedback], { "system.reportFeedback": "Ctrl+Mod+/" }, {});

const app = (name: string): LauncherApp => ({ id: `org.example.${name.replace(/\W/g, "")}`, name, icon: undefined });
const REPORT = app("Feedback");
const APPS: readonly LauncherApp[] = [...["Files", "Messages", "Settings", "Task Manager", "Tasks", "Web", "Notes"].map(app), REPORT];

const QUIT_APP = "Sketch";

/** What the screen keeps free above and below the window where it has to be lower. */
const ROOM_AROUND = 16;

const heightIn = (room: number) => Math.min(REPORT_HEIGHT, room - ROOM_AROUND);

//
// Props.
//

interface ReportDeskProps {
  readonly isOnline: boolean;
  /** An app has just quit: its notice is up. */
  readonly hasNotice: boolean;
  /** What is open at the start; the entries that show one way in set it. */
  readonly initiallyShown?: DeskShown;
}

interface KeyProps {
  readonly onPress: () => void;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  w-full
  h-full
  overflow-hidden
`;

const Mark = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  px-2
  rounded-md
  corner-continuous
  text-white/90
  open:bg-white/12
  focus-visible:ring-2
  ring-focus-ring
`;

// Behind the open launcher: a press outside it puts it away.
const Outside = tiwi.view`
  absolute
  inset-0
`;

// The launcher's surface in the middle of the screen: its plate and the room for its shadow.
const LauncherPlace = tiwi.view`
  absolute
  flex
  flex-col
  items-center
  inset-x-0
  top-[60px]
`;

// The report's window while another is in front: it takes the first press, which brings it there.
const Behind = tiwi.view`
  absolute
  inset-0
`;

const NoticePlace = tiwi.view`
  absolute
  top-9
  end-2
`;

//
// Component.
//

const Key: FC<KeyProps> = props => {
  const { onPress } = props;
  useCommandHandler(ReportFeedback, onPress);
  return null;
};

export const ReportDesk: FC<ReportDeskProps> = props => {
  const { isOnline, hasNotice, initiallyShown = "nothing" } = props;
  const draft = useReport();
  const registry = useCommandRegistry(KEYS);
  const [isOpen, setIsOpen] = useState(initiallyShown === "report");
  // Counts the times it was asked for: an open window comes to the front again.
  const [raised, setRaised] = useState(0);
  const [isLauncherOpen, setIsLauncherOpen] = useState(initiallyShown === "launcher");
  const [quitApp, setQuitApp] = useState<string | undefined>(undefined);
  // Where it was dragged to; until then, the middle of the screen.
  const [dragged, setDragged] = useState<DragPlace | undefined>(undefined);
  const bar = useRef<HostNode>(null);
  // The launcher's field has the keyboard as it opens, as on the desktop; the canvas ignores a
  // field that asks for it, so the desk asks.
  const launcher = useRef<HostNode>(null);
  useEffect(() => {
    if (isLauncherOpen && launcher.current) {
      void native.focusFirst(launcher.current);
    }
  }, [isLauncherOpen]);
  const [isNoticeGone, setIsNoticeGone] = useState(false);
  const [asked, setAsked] = useState(hasNotice);
  if (asked !== hasNotice) {
    setAsked(hasNotice);
    setIsNoticeGone(false);
  }
  const open = (quit?: string) => {
    setQuitApp(quit);
    setIsLauncherOpen(false);
    setIsOpen(true);
    setRaised(n => n + 1);
  };

  return (
    <CommandWindow registry={registry}>
      <Key onPress={() => open(quitApp)} />
      <Screen role="none">
        <Desktop
          barFrame={BAR}
          testID="report-desk"
          extra={{
            name: t`Feedback`,
            isOpen,
            raised,
            render: (isActive, room, onActivate) => room && (
              <Draggable
                place={dragged ?? [Math.max(0, Math.round((room[0] - REPORT_WIDTH) / 2)), ROOM_AROUND / 2]}
                style={{ w: REPORT_WIDTH, h: heightIn(room[1]) }}
                handle={bar}
                constraints={[within("parent")]}
                onDrag={e => setDragged(e.placed)}
              >
                <WindowChromeContext.Provider value={{ barRef: bar }}>
                  <ReportWindow
                    draft={draft}
                    isOnline={isOnline}
                    quitApp={quitApp}
                    isActive={isActive}
                    height={heightIn(room[1])}
                    isTyping
                    testID="report"
                    onClose={() => setIsOpen(false)}
                  />
                </WindowChromeContext.Provider>
                {isActive ? null : <Behind role="button" aria-label={t`Activate Feedback`} focusable={false} testID="report-behind" onPress={onActivate} />}
              </Draggable>
            ),
          }}
          systemMenu={
            <Menu
              label={t`System menu`}
              testID="system-menu"
              isInitiallyOpen={initiallyShown === "menu"}
              entries={[
                { value: "about", label: t`About This Computer`, isDisabled: true },
                { value: "report", label: t`Report Feedback…`, shortcut: "Ctrl+Mod+/" },
                { separator: true },
                { value: "lock", label: t`Lock Screen`, isDisabled: true },
              ]}
              trigger={<Mark label={t`System menu`}><Icon icon={asterisk} size={16} stroke={1.75} /></Mark>}
              onAction={value => value === "report" && open()}
            />
          }
          dockStart={<IconButton icon={layoutGrid} label={t`Launcher`} testID="open-launcher" onPress={() => setIsLauncherOpen(true)} />}
        />
        {isLauncherOpen ? (
          <>
            <Outside role="button" aria-label={t`Close`} focusable={false} testID="outside" onPress={() => setIsLauncherOpen(false)} />
            <LauncherPlace ref={launcher} role="none">
              <Fakes fakes={[
                fake(useLauncherApps, () => ({ apps: APPS, failed: undefined, start: (picked: LauncherApp) => picked.id === REPORT.id && open() })),
                fake(useAppCommands, () => ({ front: undefined, desktopCommands: [], run: () => {} })),
                fake(useIconsAhead, () => {}),
              ]}>
                <LauncherPanel testID="launcher" onClose={() => setIsLauncherOpen(false)} />
              </Fakes>
            </LauncherPlace>
          </>
        ) : null}
        {hasNotice && !isNoticeGone ? (
          <NoticePlace role="none">
            <NoticeCard
              appName={QUIT_APP}
              title={t`${QUIT_APP} quit unexpectedly`}
              body={t`You can open it again.`}
              time={t`now`}
              tile={<NoticeTile kind="appQuit" icon={undefined} isCritical={false} />}
              actions={[{ id: "open", label: t`Open Again` }, { id: "report", label: t`Report…` }]}
              place="banner"
              controls={initiallyShown === "notice" ? "shown" : "hover"}
              isAnnounced
              isCritical={false}
              isUnread={false}
              testID="quit-notice"
              onClose={() => setIsNoticeGone(true)}
              onAction={id => {
                setIsNoticeGone(true);
                if (id === "report") {
                  open(QUIT_APP);
                }
              }}
            />
          </NoticePlace>
        ) : null}
      </Screen>
    </CommandWindow>
  );
};
