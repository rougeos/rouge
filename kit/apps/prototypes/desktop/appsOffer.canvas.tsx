// What a person sees when the desktop offers the apps they had open instead of starting them
// (T1806, D242), for the owner's round: the offer three ways on the desktop as it looks today
// (black bar, dock, the column the clock opens), what is left after "Not Now", the box in the
// question before a restart and before a sign-out, and the setting. Every value is made up.
import type { FC, ReactNode } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Checkbox, Column, Dialog, Preview, Row, SegmentedControl, Switch } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AppsOfferCard, type AppsOfferDesign } from "./appsOfferCard.tsx";
import { AppsOfferStatus } from "./appsOfferStatus.tsx";
import { Desktop } from "./desktop.tsx";
import { NotificationBanners } from "./notificationBanners.tsx";
import { QuickControls } from "./quickControls.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { NOW } from "../files/fixture.ts";

//
// Types.
//

type Show = "bar" | "banner" | "column" | "mine" | "mineColumn" | "after" | "every" | "questions" | "setting";
type Apps = "one" | "five" | "gone" | "nine";

interface Offer {
  readonly count: number;
  readonly gone: number;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const W = 1440;
const H = 900;
/** The column's width (kit/design/notifications.md, section 15). */
const WIDTH = 392;

const OFFERS: Readonly<Record<Apps, Offer>> = { one: { count: 1, gone: 0 }, five: { count: 5, gone: 0 }, gone: { count: 4, gone: 1 }, nine: { count: 9, gone: 0 } };

const SHOWS: readonly { value: Show; label: string }[] = [
  { value: "bar", label: "1. Menu bar" },
  { value: "banner", label: "2. Notice" },
  { value: "column", label: "2. In the column" },
  { value: "mine", label: "3. With its answers in sight" },
  { value: "mineColumn", label: "3. After Not Now" },
  { value: "after", label: "1, 2: after Not Now" },
  { value: "every", label: "Every case" },
  { value: "questions", label: "Restart, Sign Out" },
  { value: "setting", label: "Setting" },
];

const APPS: readonly { value: Apps; label: string }[] = [
  { value: "one", label: "One app" },
  { value: "five", label: "Five apps" },
  { value: "gone", label: "Five, one since removed" },
  { value: "nine", label: "Nine apps" },
];

const EVERY: readonly { design: AppsOfferDesign; controls: "hover" | "shown"; title: string }[] = [
  { design: "buttons", controls: "hover", title: "2. At rest" },
  { design: "buttons", controls: "shown", title: "2. Under the pointer" },
  { design: "icons", controls: "shown", title: "3. With its answers in sight" },
];

const NOTES: Readonly<Record<Show, string>> = {
  bar: "1. As D242 words it: an item in the bar with a menu, and nothing else. It stays until one of the two is chosen, 7 days at most, then it goes without a word. On the locked screen and at sign-in: nothing.",
  banner: "2. Our notice: a banner once, 6 s, then it waits in the column, 7 days at most. Its two buttons show under the pointer or with the keyboard, as every notice's do, over the end of the words; this picture shows them. Not Now ends the offer. No name of an app. On the locked screen and at sign-in: nothing.",
  column: "2. The same notice in the column the clock opens, where it stays until answered, 7 days at most. The clock has the mark of a notice not yet seen until the column is opened.",
  mine: "3. The same notice, with the apps' icons and the two buttons always in sight: it asks a question, so its answers should show without the pointer. Icons, no names; past six, the rest are counted. Not Now only puts it away. On the locked screen and at sign-in: nothing.",
  mineColumn: "3. After Not Now, or once the banner has gone: the offer waits in the column the clock opens, 7 days at most. Clearing it there (the close control, or Clear All) is what ends it.",
  after: "1 and 2 after Not Now, and all three after 7 days: the offer is gone, and nothing is left in the bar or the column. Each app still opens from the dock as ever, its windows where they were.",
  every: "Each case, both notices. With one of five removed since, four are offered and one line says so. Where every one has been removed, there is no offer at all.",
  questions: "The box is ticked each time the question opens. Not ticked: the next sign-in starts with an empty desktop, and nothing is offered. With the setting off, the question has no box.",
  setting: "In Settings, under General, in a group for apps.",
};

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

const Note = tiwi.text`
  w-[1440px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Stage = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

const Panel = tiwi(Column)`
  h-full
  gap-2
  p-4
  text-primary
`;

const Heading = tiwi.text`
  px-1
  text-[13px]
  font-semibold
`;

const Empty = tiwi.text`
  py-4
  text-[13px]
  text-secondary
  text-center
`;

const Cases = tiwi(Row)`
  items-start
  gap-8
  p-6
`;

// Something behind the banners, for their material to show.
const Ground = tiwi(Column)`
  gap-4
  p-4
  rounded-xl
  bg-accent/30
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Questions = tiwi(Row)`
  items-start
  gap-4
`;

const Question = tiwi.view`
  relative
  w-[460px]
  h-[320px]
  rounded-xl
  overflow-hidden
  bg-fill-1
`;

const Pages = tiwi(Row)`
  items-start
  gap-6
`;

const SettingsPage = tiwi(Column)`
  w-[520px]
  gap-2
  p-6
  rounded-xl
  bg-surface-1
  text-primary
`;

const PageTitle = tiwi.text`
  text-xl
  font-semibold
`;

const Group = tiwi(Column)`
  gap-2
  p-4
  rounded-xl
  corner-continuous
  bg-fill-1
`;

const Explanation = tiwi.text`
  px-4
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const noop = () => undefined;

/** The desktop with nothing open, as it is when the apps were not started. */
const Screen: FC<{ readonly show: Show; readonly offer: Offer }> = props => {
  const { show, offer } = props;
  const design: AppsOfferDesign = show === "mine" || show === "mineColumn" ? "icons" : "buttons";
  const isOpen = show === "column" || show === "mineColumn" || show === "after";
  const frame = { ...barFrame("r16", "black", { w: W, h: 28, pad: 16, firstH: 18, lastH: 18 })!, ps: 16, pe: 16 };
  const card = (place: "banner" | "column") => (
    <AppsOfferCard design={design} count={offer.count} gone={offer.gone} place={place} controls="shown" testID="offer" onOpen={noop} onDismiss={noop} />
  );
  const panel = (
    <Panel role="group" aria-label={t`Notifications`} appearance="dark">
      <QuickControls isDoNotDisturb={false} testID="offer-controls" onDoNotDisturb={noop} />
      <Heading><Tr>Notifications</Tr></Heading>
      {show === "after" ? <Empty><Tr>No Notifications</Tr></Empty> : card("column")}
    </Panel>
  );

  return (
    <Stage role="none">
      <ScreenMask corner="r16" w={W} h={H}>
        <Stage role="none">
          <Desktop
            layout="bar-and-dock"
            initialFocus={null}
            hasWindows={false}
            isDockIdle
            barFrame={frame}
            statusStart={show === "bar" ? <Preview><AppsOfferStatus count={offer.count} gone={offer.gone} isInitiallyOpen testID="offer-status" onOpen={noop} onDismiss={noop} /></Preview> : undefined}
            clock={{ isOpen, isDoNotDisturb: false, hasControls: true, onPress: noop }}
            crop={{ width: WIDTH, isOpen, screenWidth: W, screenHeight: H, panel, onDesktopPress: noop }}
            testID="offer-desktop"
          />
          <NotificationBanners>{show === "banner" || show === "mine" ? card("banner") : undefined}</NotificationBanners>
        </Stage>
      </ScreenMask>
    </Stage>
  );
};

/** Each case as a banner, the two designs side by side. */
const Every: FC = () => (
  <Cases role="none">
    {EVERY.map(({ design, controls, title }) => (
      <Ground key={title} role="none">
        <Caption>{title}</Caption>
        {APPS.map(apps => (
          <Column key={apps.value} className="gap-1" role="none">
            <Caption>{apps.label}</Caption>
            <AppsOfferCard design={design} {...OFFERS[apps.value]} place="banner" controls={controls} testID={`every-${design}-${controls}-${apps.value}`} onOpen={noop} onDismiss={noop} />
          </Column>
        ))}
      </Ground>
    ))}
  </Cases>
);

const Asked: FC<{ readonly title: string; readonly children: ReactNode }> = props => {
  const { title, children } = props;
  return (
    <Column className="gap-1" role="none">
      <Caption>{title}</Caption>
      <Question role="none">
        <Preview>{children}</Preview>
      </Question>
    </Column>
  );
};

const BeforeTheEnd: FC = () => (
  <Questions role="none">
    <Asked title="Restart">
      <Dialog title={t`Restart?`} description={t`Your apps close and the computer restarts.`} confirmLabel={t`Restart`} onConfirm={noop} onCancel={noop}>
        <Checkbox isInitiallyChecked>{t.string`Open Them Again When You Sign In`}</Checkbox>
      </Dialog>
    </Asked>
    <Asked title="Sign out">
      <Dialog title={t`Sign Out?`} description={t`Your apps close.`} confirmLabel={t`Sign Out`} onConfirm={noop} onCancel={noop}>
        <Checkbox isInitiallyChecked>{t.string`Open Them Again When You Sign In`}</Checkbox>
      </Dialog>
    </Asked>
    <Asked title="With the setting off">
      <Dialog title={t`Restart?`} description={t`Your apps close and the computer restarts.`} confirmLabel={t`Restart`} onConfirm={noop} onCancel={noop} />
    </Asked>
  </Questions>
);

const Setting: FC = () => (
  <Pages role="none">
    {([true, false] as const).map(isOn => (
      <SettingsPage key={String(isOn)} role="none">
        <PageTitle><Tr>General</Tr></PageTitle>
        <Caption><Tr>Apps</Tr></Caption>
        <Group role="none">
          <Switch isChecked={isOn} onChange={noop}>{t.string`Open Apps Again When You Sign In`}</Switch>
        </Group>
        <Explanation>
          {isOn
            ? <Tr>The apps you had open come back, with their windows where they were. Hold Shift while signing in to leave them closed once.</Tr>
            : <Tr>Signing in shows an empty desktop.</Tr>}
        </Explanation>
      </SettingsPage>
    ))}
  </Pages>
);

//
// Entries.
//

export const AppsYouHad = entry("Desktop: the apps you had open", () => {
  const k = useKnobs({
    show: knob<Show>("banner", SHOWS.map(s => s.value)),
    apps: knob<Apps>("five", APPS.map(a => a.value)),
  });
  const isScreen = k.show !== "every" && k.show !== "questions" && k.show !== "setting";
  return (
    <Page>
      <Controls role="none">
        <SegmentedControl label="Show" options={[...SHOWS]} value={k.show} size="small" testID="offer-show" onChange={v => setKnobs({ show: v })} />
        <SegmentedControl label="Apps" options={[...APPS]} value={k.apps} size="small" testID="offer-apps" onChange={v => setKnobs({ apps: v })} />
      </Controls>
      <Note>{NOTES[k.show]}</Note>
      {isScreen ? <Screen key={k.show} show={k.show} offer={OFFERS[k.apps]} /> : null}
      {k.show === "every" ? <Every /> : null}
      {k.show === "questions" ? <BeforeTheEnd /> : null}
      {k.show === "setting" ? <Setting /> : null}
    </Page>
  );
}, { group: GROUP, size: [W + 48, H + 130], padding: 24, background: "sunken", now: NOW });
