// The notices in the column the clock opens, under its tiles and bars. They are one stop of the
// keyboard's focus group: the arrows move among them, and Delete clears the one that has it.
//
// Under them, where something was cleared in the last day, a button shows the cleared ones in the
// same list, dimmed, below the others (T2072). It is not remembered: the column opens without them.
import { useEffect, useState, type FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { NoticeGroup } from "./noticeGroup.tsx";
import type { NoticeView } from "./noticeView.ts";
import { groupKeyOf } from "./rules.ts";
import { useNoticeList } from "./useNoticeList.ts";

//
// Props.
//

interface NoticeListProps {
  readonly testID: string;
  /** An app was asked for from a notice: the column has done what it was opened for. */
  readonly onOpened: () => void;
}

//
// Style.
//

const Section = tiwi(Column)`
  gap-2
  pt-2
`;

const Heading = tiwi(Row)`
  items-center
  justify-between
  min-h-6
  px-1
`;

const HeadingText = tiwi.text`
  text-[13px]
  font-semibold
`;

// What a notice pushes as it comes or goes follows on the standard's Resize.
const Items = tiwi(Column)`
  gap-3
  motion-resize
`;

const Empty = tiwi.text`
  py-4
  text-[13px]
  text-secondary
  text-center
`;

const Footer = tiwi(Row)`
  flex-wrap
  items-center
  justify-between
  gap-2
  pt-2
  border-t-hairline
  border-line-1
`;

// The settings stay at the end side, with the button of the cleared ones or without it.
const Settings = tiwi(Row)`
  grow
  justify-end
`;

//
// Component.
//

export const NoticeList: FC<NoticeListProps> = props => {
  const { testID, onOpened } = props;
  const { groups, cleared, open, clear, remove, openSettings } = useNoticeList();
  const [isClearedWanted, setIsClearedWanted] = useState(false);
  const isClearedShown = isClearedWanted && cleared.length > 0;
  // The last of them went: the next one cleared is not shown by itself.
  useEffect(() => {
    if (isClearedWanted && cleared.length === 0) {
      setIsClearedWanted(false);
    }
  }, [isClearedWanted, cleared.length]);
  const openAndLeave = (notice: NoticeView) => {
    open(notice);
    onOpened();
  };
  const openSettingsAndLeave = () => {
    openSettings?.();
    onOpened();
  };
  const clearAll = () => clear(groups.flat().map(notice => notice.id));

  return (
    <Section role="group" aria-label={t`Notifications`} testID={testID}>
      <Heading role="none">
        <HeadingText role="heading">{t`Notifications`}</HeadingText>
        {groups.length > 0 ? <Button size="small" variant="light" testID={`${testID}-clear-all`} onPress={clearAll}>{t`Clear All`}</Button> : null}
      </Heading>
      {groups.length === 0 ? <Empty testID={`${testID}-empty`}>{t`No Notifications`}</Empty> : null}
      {/* There with nothing to show too, so that the cleared ones come and go inside it, in motion. */}
      {groups.length > 0 || cleared.length > 0 ? (
        <Items role="list" aria-label={t`Notifications`} focusGroup testID={`${testID}-list`}>
          {groups.map(notices => (
            <NoticeGroup
              key={groupKeyOf(notices[0]!)}
              notices={notices}
              testID={`${testID}-${notices[0]!.kind}`}
              onOpen={openAndLeave}
              onClear={clear}
            />
          ))}
          {isClearedShown ? cleared.map(notices => (
            <NoticeGroup
              key={`cleared-${groupKeyOf(notices[0]!)}`}
              notices={notices}
              isCleared
              testID={`${testID}-cleared-${notices[0]!.kind}`}
              onOpen={openAndLeave}
              onClear={remove}
            />
          )) : null}
        </Items>
      ) : null}
      {cleared.length > 0 || openSettings ? (
        <Footer role="none">
          {cleared.length > 0 ? (
            <Button variant="light" testID={`${testID}-cleared-toggle`} onPress={() => setIsClearedWanted(!isClearedShown)}>
              {isClearedShown ? t`Hide Recently Cleared` : t`Show Recently Cleared`}
            </Button>
          ) : null}
          {openSettings ? (
            <Settings role="none">
              <Button variant="light" testID={`${testID}-settings`} onPress={openSettingsAndLeave}>{t`Notification Settings…`}</Button>
            </Settings>
          ) : null}
        </Footer>
      ) : null}
    </Section>
  );
};
