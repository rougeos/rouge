// The notices in the column the clock opens, under its tiles and bars. They are one stop of the
// keyboard's focus group: the arrows move among them, and Delete clears the one that has it.
//
// The cleared ones of the last day are behind "Recently Cleared" (T2072): a press puts them in the
// list's place, under a way back, and Escape goes back before it closes the column. It is not
// remembered: the column opens on the notices.
import { useEffect, useRef, useState, type FC } from "react";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { Button, Column, IconButton, Row } from "@rouge-kit/components";
import { chevronLeft, rotateCcwClock } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { NoticeGroup } from "./noticeGroup.tsx";
import type { NoticeView } from "./noticeView.ts";
import { groupKeyOf } from "./rules.ts";
import { useNoticeList } from "./useNoticeList.ts";

//
// Constants.
//

const BACK_KEYS = ["Escape"];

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
  gap-2
  min-h-6
  px-1
`;

const HeadingText = tiwi.text`
  grow
  text-[13px]
  font-semibold
`;

const HeadingControls = tiwi(Row)`
  items-center
  gap-2
`;

// How long the cleared ones stay, said where they are.
const Kept = tiwi.text`
  px-1
  text-[11px]
  text-secondary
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

const WayIn = tiwi(Row)`
  justify-center
`;

//
// Component.
//

export const NoticeList: FC<NoticeListProps> = props => {
  const { testID, onOpened } = props;
  const { groups, cleared, wayIn, open, clear, remove } = useNoticeList();
  const [isClearedWanted, setIsClearedWanted] = useState(false);
  const isShowingCleared = isClearedWanted && cleared.length > 0;
  // The last one went: back on the notices, and there to stay as the next one is cleared.
  useEffect(() => {
    if (isClearedWanted && cleared.length === 0) {
      setIsClearedWanted(false);
    }
  }, [isClearedWanted, cleared.length]);
  const headingRef = useRef<HostNode | null>(null);
  const wayInRef = useRef<HostNode | null>(null);
  // The focus goes with the view, and brings it into sight: the heading of the cleared ones,
  // however far down the way to them was, and on the way back that way again.
  const show = () => {
    setIsClearedWanted(true);
    void native.focusFirst(headingRef);
  };
  const goBack = () => {
    setIsClearedWanted(false);
    void native.focusFirst(wayInRef);
  };
  const onBackKey = (_e: KeyDownEvent) => goBack();
  const openAndLeave = (notice: NoticeView) => {
    open(notice);
    onOpened();
  };
  const clearAll = () => clear(groups.flat().map(notice => notice.id));

  return (
    <Section
      role="group"
      aria-label={isShowingCleared ? t`Recently Cleared` : t`Notifications`}
      testID={testID}
      keys={isShowingCleared ? BACK_KEYS : undefined}
      onKeyDown={isShowingCleared ? onBackKey : undefined}
    >
      {isShowingCleared ? (
        <>
          <Heading ref={headingRef} key="cleared-heading" role="none">
            <HeadingControls role="none">
              <IconButton label={t`Back to Notifications`} icon={chevronLeft} size="small" variant="light" isRound testID={`${testID}-back`} onPress={goBack} />
              <HeadingText role="heading">{t`Recently Cleared`}</HeadingText>
            </HeadingControls>
          </Heading>
          <Kept>{t`Kept for a day`}</Kept>
          <Items key="cleared" role="list" aria-label={t`Recently Cleared`} focusGroup testID={`${testID}-cleared`}>
            {cleared.map(notices => (
              <NoticeGroup
                key={groupKeyOf(notices[0]!)}
                notices={notices}
                isCleared
                testID={`${testID}-cleared-${notices[0]!.kind}`}
                onOpen={openAndLeave}
                onClear={remove}
              />
            ))}
          </Items>
        </>
      ) : (
        <>
          <Heading key="heading" role="none">
            <HeadingText role="heading">{t`Notifications`}</HeadingText>
            <HeadingControls role="none">
              {wayIn === "heading" && cleared.length > 0 ? (
                <Row ref={wayInRef} role="none">
                  <IconButton label={t`Recently Cleared`} icon={rotateCcwClock} size="small" variant="light" testID={`${testID}-cleared-open`} onPress={show} />
                </Row>
              ) : null}
              {groups.length > 0 ? <Button size="small" variant="light" testID={`${testID}-clear-all`} onPress={clearAll}>{t`Clear All`}</Button> : null}
            </HeadingControls>
          </Heading>
          {groups.length === 0 ? (
            <Empty testID={`${testID}-empty`}>{t`No Notifications`}</Empty>
          ) : (
            <Items key="notices" role="list" aria-label={t`Notifications`} focusGroup testID={`${testID}-list`}>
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
          {wayIn === "end" && cleared.length > 0 ? (
            <WayIn ref={wayInRef} role="none">
              <Button size="small" variant="light" isBare icon={rotateCcwClock} testID={`${testID}-cleared-open`} onPress={show}>{t`Recently Cleared`}</Button>
            </WayIn>
          ) : null}
        </>
      )}
    </Section>
  );
};
