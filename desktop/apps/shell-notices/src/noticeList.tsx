// The notices in the column the clock opens, under its tiles and bars. They are one stop of the
// keyboard's focus group: the arrows move among them, and Delete clears the one that has it. The
// keyboard goes to a neighbor as that one leaves: an element that is removed takes the focus with it.
//
// The list stays while it is empty, so that the last group, and all of them at Clear All, have
// something to leave from. A group that a new notice, or the clearing of its newest, takes elsewhere
// is drawn anew there (rules.ts, placesAfter).
import { useEffect, useRef, useState, type FC, type RefObject } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { Button, Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { NoticeGroup } from "./noticeGroup.tsx";
import type { NoticeView } from "./noticeView.ts";
import { focusAfter, placesAfter } from "./rules.ts";
import { useCameLater } from "./useCameLater.ts";
import { useNoticeList } from "./useNoticeList.ts";

//
// Props.
//

interface NoticeListProps {
  readonly testID: string;
  /** An app was asked for from a notice: the column has done what it was opened for. */
  readonly onOpened: () => void;
  /** The last notice left while the keyboard was in the list: it is to be put somewhere else. */
  readonly onEmptied: () => void;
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

  ${{
    motion: {
      leaves: `
        exit-standard-blur
      `,
      both: `
        enter-standard-blur
        exit-standard-blur
      `,
    },
  }}
`;

//
// Component.
//

export const NoticeList: FC<NoticeListProps> = props => {
  const { testID, onOpened, onEmptied } = props;
  const { groups, open, clear } = useNoticeList();
  // The groups that show all their notices, by key.
  const [opened, setOpened] = useState<ReadonlySet<string>>(() => new Set());
  // Each group's place, and by it the key it is drawn with.
  const [kept, setKept] = useState(() => placesAfter([], groups));
  const places = placesAfter(kept, groups);
  if (places !== kept) {
    setKept(places);
  }
  const keys = places.map(place => place.key);
  const drawn = places.map(place => `${place.key} ${place.turn}`);
  const isGroupNew = useCameLater(drawn);
  const isEmptyNew = useCameLater(groups.length === 0 ? ["empty"] : []);
  // The notices drawn, in the order drawn, and the focus target of each, the same ref while it is drawn.
  const cards = groups.flatMap((notices, i) => (opened.has(keys[i]!) ? notices : notices.slice(0, 1)).map(notice => [notice.id, drawn[i]!] as const));
  const shown = cards.map(([id]) => id);
  const targets = useRef(new Map<number, RefObject<HostNode | null>>());
  const targetOf = (id: number) => {
    const known = targets.current.get(id) ?? { current: null };
    targets.current.set(id, known);
    return known;
  };
  // The notice whose card has the keyboard, and whether the heading, where Clear All is, has it.
  const focused = useRef<number | undefined>(undefined);
  const isInHeading = useRef(false);
  const before = useRef(cards);
  useEffect(() => {
    const had = focused.current;
    const was = before.current.map(([id]) => id);
    // The card that has the keyboard was drawn anew with its group, elsewhere: the focus went with the old one.
    const isDrawnAnew = had !== undefined && before.current.some(([id, group]) => id === had && cards.some(([now, other]) => now === had && other !== group));
    before.current = cards;
    for (const id of targets.current.keys()) {
      if (!shown.includes(id)) {
        targets.current.delete(id);
      }
    }
    if (shown.length === 0 && was.length > 0 && (had !== undefined || isInHeading.current)) {
      focused.current = undefined;
      isInHeading.current = false;
      onEmptied();
      return;
    }
    const next = had === undefined ? undefined : isDrawnAnew ? had : focusAfter(was, shown, had);
    const to = next === undefined ? undefined : targets.current.get(next)?.current;
    if (to) {
      focused.current = next;
      native.focus(to);
    }
  });
  const keep = (id: number, hasFocus: boolean) => {
    if (hasFocus) {
      focused.current = id;
    } else if (focused.current === id) {
      focused.current = undefined;
    }
  };
  const openAndLeave = (notice: NoticeView) => {
    open(notice);
    onOpened();
  };
  const clearAll = () => clear(groups.flat().map(notice => notice.id));
  const toggle = (key: string) => setOpened(now => new Set(now.has(key) ? [...now].filter(other => other !== key) : [...now, key]));

  return (
    <Section role="group" aria-label={t`Notifications`} testID={testID}>
      <Heading role="none" onFocusWithin={(hasFocus: boolean) => { isInHeading.current = hasFocus; }}>
        <HeadingText role="heading">{t`Notifications`}</HeadingText>
        {groups.length > 0 ? <Button size="small" variant="light" testID={`${testID}-clear-all`} onPress={clearAll}>{t`Clear All`}</Button> : null}
      </Heading>
      <Items role={groups.length > 0 ? "list" : "none"} aria-label={groups.length > 0 ? t`Notifications` : undefined} focusGroup testID={`${testID}-list`}>
        {groups.map((notices, i) => (
          <NoticeGroup
            key={drawn[i]}
            notices={notices}
            isAllShown={opened.has(keys[i]!)}
            isNew={isGroupNew(drawn[i]!)}
            // One name for each group: the renderer tells what leaves from what comes by it.
            testID={`${testID}-${notices[0]!.app === "" ? notices[0]!.kind : `app-${notices[0]!.app}`}`}
            turn={places[i]!.turn}
            focusRefOf={targetOf}
            onOpen={openAndLeave}
            onClear={clear}
            onToggle={() => toggle(keys[i]!)}
            onKeyboardWithin={keep}
          />
        ))}
        {groups.length === 0 ? <Empty testID={`${testID}-empty`} $motion={isEmptyNew("empty") ? "both" : "leaves"}>{t`No Notifications`}</Empty> : null}
      </Items>
    </Section>
  );
};
