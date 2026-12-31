// One app's notices in the column, or one kind's of the desktop's: the newest, and the others
// behind a button. No header names the group (kit/design/notifications.md, section 15).
import { useState, type FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { NoticeCard } from "./noticeCard.tsx";
import { NoticeTile } from "./noticeTile.tsx";
import type { NoticeView } from "./noticeView.ts";

//
// Props.
//

interface NoticeGroupProps {
  /** The newest first; at least one. */
  readonly notices: readonly NoticeView[];
  readonly testID: string;
  /** Cleared ones, shown again under the others. */
  readonly isCleared?: boolean;
  readonly onOpen: (notice: NoticeView) => void;
  readonly onClear: (ids: readonly number[]) => void;
}

//
// Style.
//

// A group leaves by the standard exit. It names no spring, which would time the exit too: the list
// around it has the Resize on which what follows moves up.
const Group = tiwi(Column)`
  gap-2
  exit-standard-blur

  ${{
    cleared: `
      enter-standard-blur
    `,
  }}
`;

const More = tiwi(Row)`
  justify-end
`;

//
// Component.
//

export const NoticeGroup: FC<NoticeGroupProps> = props => {
  const { notices, testID, isCleared, onOpen, onClear } = props;
  const [isAllShown, setIsAllShown] = useState(false);
  const shown = isAllShown ? notices : notices.slice(0, 1);
  const others = notices.length - 1;
  const name = notices[0]!.appName;

  return (
    <Group role="listitem" testID={testID} $cleared={isCleared}>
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
          isAnnounced={false}
          isCritical={notice.isCritical}
          isUnread={notice.isUnread && !isCleared}
          isCleared={isCleared}
          testID={`column-${notice.kind}-${notice.id}`}
          onOpen={notice.isOpenable ? () => onOpen(notice) : undefined}
          onClose={() => onClear([notice.id])}
          onAction={id => (id === "dismiss" ? onClear([notice.id]) : onOpen(notice))}
        />
      ))}
      {others > 0 ? (
        <More role="none">
          <Button size="small" variant="light" testID={`${testID}-toggle`} onPress={() => setIsAllShown(!isAllShown)}>
            {isAllShown ? t`Show Less` : t`${plural(others, { other: "#" })} more from ${name}`}
          </Button>
        </More>
      ) : null}
    </Group>
  );
};
