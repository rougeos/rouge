// The offer to open the apps a person had, as a notice of ours (T1806, D242): the desktop's own
// notice card, so that it looks and moves as every other notice. Two designs to choose between:
// "buttons", the card as it is today, its two answers in its corner under the pointer, where
// "Not Now" ends the offer; and "icons", which shows the apps' icons and keeps the answers in sight,
// since it is a question. There "Not Now" only puts the banner away: the offer waits in the column,
// where it has no "Not Now", and clearing it there is what ends it.
// The words hold for every reason the apps were not opened by themselves, so they name none.
import type { FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { calendar, folder, image, messageCircle, rotateCcwClock, terminal, type Icon as IconData } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { plural, t, type Text } from "@rouge-kit/intl";
import { NoticeCard, type NoticeCardControls } from "@rouge-kit/shell-notices/noticeCard";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

export type AppsOfferDesign = "buttons" | "icons";

//
// Constants.
//

const APP_ICONS: readonly IconData[] = [folder, messageCircle, image, calendar, terminal];

//
// Props.
//

interface AppsOfferCardProps {
  readonly design: AppsOfferDesign;
  /** How many of the apps can still be opened. */
  readonly count: number;
  /** How many have been removed since. */
  readonly gone: number;
  readonly place: "banner" | "column";
  readonly controls: NoticeCardControls;
  readonly testID: string;
  readonly onOpen: () => void;
  readonly onDismiss: () => void;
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
  bg-[#6b7280]
  text-white
`;

const Footer = tiwi(Column)`
  gap-2
`;

const Apps = tiwi(Row)`
  gap-1.5
`;

const Answers = tiwi(Row)`
  flex-wrap
  gap-1.5
`;

//
// Component.
//

export const AppsOfferCard: FC<AppsOfferCardProps> = props => {
  const { design, count, gone, place, controls, testID, onOpen, onDismiss } = props;
  const title: Text = t`${plural(count, { one: "Open the app you had?", other: "Open the # apps you had?" })}`;
  const lead: Text = t`${plural(count, { one: "It was not opened by itself this time. Nothing is lost.", other: "They were not opened by themselves this time. Nothing is lost." })}`;
  // Two lines at most: where an app is gone, saying so takes the place of the why.
  const body: Text = gone > 0 ? t`Nothing is lost. ${plural(gone, { one: "One app has since been removed.", other: "# apps have since been removed." })}` : lead;
  const open: Text = t`${plural(count, { one: "Open the App You Had", other: "Open the Apps You Had" })}`;
  const hasIcons = design === "icons";

  return (
    <NoticeCard
      appName={t`System`}
      title={title}
      body={body}
      time={place === "banner" ? "9:41 AM" : "Mon"}
      tile={<Tile role="none"><Icon icon={rotateCcwClock} size={18} stroke={1.75} /></Tile>}
      actions={hasIcons ? [] : [{ id: "open", label: open }, { id: "dismiss", label: t`Not Now` }]}
      footer={hasIcons ? (
        <Footer role="none">
          <Apps role="none">
            {APP_ICONS.slice(0, count).map(icon => <Tile key={icon.name} role="none"><Icon icon={icon} size={18} stroke={1.75} /></Tile>)}
          </Apps>
          <Answers role="none">
            <Button size="small" variant="primary" testID={`${testID}-open-apps`} onPress={onOpen}>{open}</Button>
            {place === "banner" ? <Button size="small" testID={`${testID}-not-now`} onPress={onDismiss}>{t`Not Now`}</Button> : null}
          </Answers>
        </Footer>
      ) : undefined}
      place={place}
      controls={controls}
      isAnnounced={place === "banner"}
      isCritical={false}
      isUnread={place === "column"}
      testID={testID}
      onClose={onDismiss}
      onAction={id => (id === "open" ? onOpen() : onDismiss())}
    />
  );
};
