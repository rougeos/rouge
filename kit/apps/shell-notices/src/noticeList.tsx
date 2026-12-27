// The notices in the column the clock opens, under its tiles and bars. They are one stop of the
// keyboard's focus group: the arrows move among them, and Delete clears the one that has it.
import type { FC } from "react";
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

//
// Component.
//

export const NoticeList: FC<NoticeListProps> = props => {
  const { testID, onOpened } = props;
  const { groups, open, clear } = useNoticeList();
  const openAndLeave = (notice: NoticeView) => {
    open(notice);
    onOpened();
  };
  const clearAll = () => clear(groups.flat().map(notice => notice.id));

  return (
    <Section role="group" aria-label={t`Notifications`} testID={testID}>
      <Heading role="none">
        <HeadingText role="heading">{t`Notifications`}</HeadingText>
        {groups.length > 0 ? <Button size="small" variant="light" testID={`${testID}-clear-all`} onPress={clearAll}>{t`Clear All`}</Button> : null}
      </Heading>
      {groups.length === 0 ? (
        <Empty testID={`${testID}-empty`}>{t`No Notifications`}</Empty>
      ) : (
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
        </Items>
      )}
    </Section>
  );
};
