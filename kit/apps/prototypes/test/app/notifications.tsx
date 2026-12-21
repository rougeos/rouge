// Notifications under test (test/behaviour.py, notification_checks; T203): a field that has the
// focus, two banners (a message and a critical notice) posted a moment after it opens, and a
// clock button that opens the notification center, with clearing that works. The checks see
// that a banner is announced and named without taking the focus, that its controls (the close
// control and the actions) are absent at rest and shown under the pointer and with the keyboard,
// that an action is done in one press, and that the center is a list reached and left by the
// keyboard. The last action done is written under the clock.
import { useEffect, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Text, TextInput } from "@rouge-kit/components";
import { NotificationCard } from "../../desktop/notificationCard.tsx";
import { NotificationCenter } from "../../desktop/notificationCenter.tsx";
import { IN_CENTER, NOTICES, type Notice, type NoticeSource } from "../../desktop/notifications.ts";

//
// Constants.
//

/** The banners arrive this long after the window opens, while the field has the focus. */
const POST_AFTER_MS = 3000;

const noop = () => undefined;

//
// Style.
//

const Layout = tiwi(Row)`
  w-full
  h-full
  items-start
  gap-6
  p-6
  bg-surface-1
`;

const Side = tiwi(Column)`
  w-[240px]
  gap-3
`;

const Banners = tiwi(Column)`
  gap-2
`;

const CenterLayer = tiwi.view`
  w-[384px]
`;

//
// Component.
//

const App: FC = () => {
  const [banners, setBanners] = useState<Notice[]>([]);
  const [notices, setNotices] = useState<Notice[]>([...IN_CENTER]);
  const [openSources, setOpenSources] = useState<NoticeSource[]>([]);
  const [isOpen, setIsOpen] = useState(false);
  const [done, setDone] = useState("");
  useEffect(() => {
    const t = setTimeout(() => setBanners([NOTICES.message, NOTICES.battery]), POST_AFTER_MS);
    return () => clearTimeout(t);
  }, []);

  return (
    <Layout>
      <Side>
        <TextInput label="Note" shouldAutoFocus testID="notify-field" />
        <Button testID="notify-clock" isOpen={isOpen} popup="dialog" label="Notification Center" onPress={() => setIsOpen(o => !o)}>4:40 PM</Button>
        <Text testID="notify-done">{done || "Nothing done"}</Text>
      </Side>
      <Banners role="none">
        {banners.map(n => (
          <NotificationCard
            key={n.id}
            notice={n}
            place="banner"
            controls="hover"
            isAnnounced
            testID={`notify-banner-${n.id}`}
            onOpen={noop}
            onClose={() => setBanners(bs => bs.filter(b => b.id !== n.id))}
            onAction={(action, reply) => { setDone(`${n.id}: ${action}${reply === undefined ? "" : ` ${reply}`}`); setBanners(bs => bs.filter(b => b.id !== n.id)); }}
          />
        ))}
      </Banners>
      {isOpen ? (
        <CenterLayer role="none" overlay={{ anchor: "notify-clock", side: "bottom", align: "start", gap: 8, modal: true }} onDismiss={() => setIsOpen(false)}>
          <NotificationCenter
            design="side"
            notices={notices}
            openSources={openSources}
            isDoNotDisturb={false}
            noticeControls="always"
            height={600}
            testID="notify-center"
            onOpen={id => setNotices(ns => ns.filter(n => n.id !== id))}
            onClear={id => setNotices(ns => ns.filter(n => n.id !== id))}
            onClearGroup={source => setNotices(ns => ns.filter(n => n.source !== source))}
            onClearAll={() => setNotices([])}
            onToggleGroup={source => setOpenSources(os => (os.includes(source) ? os.filter(s => s !== source) : [...os, source]))}
            onDoNotDisturb={noop}
            onAction={noop}
          />
        </CenterLayer>
      ) : null}
    </Layout>
  );
};

render(<App />);
