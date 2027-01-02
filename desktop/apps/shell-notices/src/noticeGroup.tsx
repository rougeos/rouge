// One app's notices in the column, or one kind's of the desktop's: the newest, and the others
// behind a button. No header names the group (kit/design/notifications.md, section 15).
//
// A group and its cards come and go on the standard entrance and exit with a blur (kit/docs/motion.md),
// and what they push follows on its Resize. Those that were there with the column come with it.
import { useEffect, useRef, type FC, type RefObject } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { Button, Column, Row } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { NoticeCard } from "./noticeCard.tsx";
import { NoticeTile } from "./noticeTile.tsx";
import type { NoticeView } from "./noticeView.ts";
import { useCameLater } from "./useCameLater.ts";

//
// Props.
//

interface NoticeGroupProps {
  /** The newest first; at least one. */
  readonly notices: readonly NoticeView[];
  /** All of them are shown, not the newest alone. */
  readonly isAllShown: boolean;
  /** The group came after the column did: it has an entrance. */
  readonly isNew: boolean;
  readonly testID: string;
  /** How often the group has been drawn anew in another place. */
  readonly turn: number;
  /** The ref of a notice's focus target. */
  readonly focusRefOf: (id: number) => RefObject<HostNode | null>;
  readonly onOpen: (notice: NoticeView) => void;
  readonly onClear: (ids: readonly number[]) => void;
  readonly onToggle: () => void;
  readonly onKeyboardWithin: (id: number, hasFocus: boolean) => void;
}

//
// Style.
//

// A group enters and leaves by the standard's names. It names no spring, which would time those too: the
// list around it has the Resize on which what follows moves up.
const Group = tiwi.view`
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

// Inside it, so that a card and the button follow as the cards over them come and go, and so that a card
// taken away has a parent that stays and plays its exit.
const Cards = tiwi(Column)`
  gap-2
  motion-resize
`;

// The button's two faces are two buttons: one leaves where it stood and the other comes in where it belongs,
// and neither travels over a card nor changes its width on the way.
const More = tiwi(Row)`
  justify-end
  exit-standard-blur

  ${{
    comes: `
      enter-standard-blur
    `,
  }}
`;

//
// Component.
//

export const NoticeGroup: FC<NoticeGroupProps> = props => {
  const { notices, isAllShown, isNew, testID, turn, focusRefOf, onOpen, onClear, onToggle, onKeyboardWithin } = props;
  const shown = isAllShown ? notices : notices.slice(0, 1);
  const cameLater = useCameLater(shown.map(notice => notice.id));
  const others = notices.length - 1;
  const name = notices[0]!.appName;
  // A name of its own in each place: what comes under the name of what is leaving is taken for it, come
  // back, and moves from there.
  const anew = turn === 0 ? "" : `-${turn}`;
  const face = others > 0 ? (isAllShown ? "less" : "more") : undefined;
  const isFaceNew = useCameLater(face ? [face] : []);
  // The keyboard stays on the button as one face takes the other's place.
  const button = useRef<HostNode | null>(null);
  const hasKeyboard = useRef(false);
  useEffect(() => {
    if (hasKeyboard.current && button.current) {
      void native.focusFirst(button.current);
    }
  }, [isAllShown]);

  return (
    <Group role="listitem" testID={`${testID}${anew}`} $motion={isNew ? "both" : "leaves"}>
      <Cards role="none">
        {shown.map(notice => (
          <NoticeCard
            key={notice.id}
            appName={notice.appName}
            title={notice.title}
            body={notice.body}
            time={notice.time}
            tile={<NoticeTile kind={notice.kind} icon={notice.icon} isCritical={notice.isCritical} />}
            actions={notice.actions}
            place="column"
            controls="hover"
            motion={cameLater(notice.id) ? "both" : "leaves"}
            isAnnounced={false}
            isCritical={notice.isCritical}
            isUnread={notice.isUnread}
            focusRef={focusRefOf(notice.id)}
            testID={`column-${notice.kind}-${notice.id}${anew}`}
            onOpen={notice.isOpenable ? () => onOpen(notice) : undefined}
            onClose={() => onClear([notice.id])}
            onAction={id => (id === "dismiss" ? onClear([notice.id]) : onOpen(notice))}
            onKeyboardWithin={hasFocus => onKeyboardWithin(notice.id, hasFocus)}
          />
        ))}
        {face ? (
          <More key={face} ref={button} role="none" onFocusWithin={(hasFocus: boolean) => { hasKeyboard.current = hasFocus; }} $comes={isFaceNew(face)}>
            <Button size="small" variant="light" testID={`${testID}-toggle`} onPress={onToggle}>
              {isAllShown ? t`Show Less` : t`${plural(others, { other: "#" })} more from ${name}`}
            </Button>
          </More>
        ) : null}
      </Cards>
    </Group>
  );
};
