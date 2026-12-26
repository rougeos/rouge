// One notification of the prototype, as a banner over the screen or as a row of the notification
// center (T203): the card is the desktop's own (@rouge-kit/shell-notices/noticeCard, T1781), so that
// the canvas shows what the desktop shows. Here are the made-up apps' tiles, the picture and the
// reply field.
import { useState, type FC, type RefObject } from "react";
import { tiwi } from "@rouge-kit/style";
import type { HostNode } from "@rouge-kit/react";
import { Button, Icon, Row, TextInput } from "@rouge-kit/components";
import { NoticeCard, type NoticeCardControls, type NoticeCardMotion, type NoticeCardPlace } from "@rouge-kit/shell-notices/noticeCard";
import { CRITICAL_ICON, SOURCES, type Notice } from "./notifications.ts";
import { strings } from "./strings.ts";
import { Poster } from "../materials/poster.tsx";

//
// Types.
//

export type NotificationCardPlace = NoticeCardPlace;
export type NotificationCardControls = NoticeCardControls;
export type NotificationCardMotion = NoticeCardMotion;

//
// Constants.
//

const S = strings.notifications;

const PICTURE = 48;

//
// Props.
//

interface NotificationCardProps {
  readonly notice: Notice;
  readonly place: NotificationCardPlace;
  readonly controls: NotificationCardControls;
  /** Default: at once. */
  readonly motion?: NotificationCardMotion;
  /** A banner announces itself: a status, or an alert when critical. A center row does not: it
   *  is an item of the center's list. */
  readonly isAnnounced: boolean;
  /** The text area, for the desktop's key to move the focus to (a banner). */
  readonly focusRef?: RefObject<HostNode | null>;
  readonly testID: string;
  /** A press on the card: the notice opens in its app and leaves the screen and the center. */
  readonly onOpen: () => void;
  /** Its close control (a banner: it leaves the screen and stays in the center; a center row:
   *  it is cleared). */
  readonly onClose: () => void;
  readonly onAction: (action: string, reply: string | undefined) => void;
  /** The pointer came over the card or left it. */
  readonly onPointerOver?: (isOver: boolean) => void;
}

//
// Style.
//

const Tile = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-8
  rounded-lg
  corner-continuous
  text-white

  ${{
    source: {
      messages: "bg-[#3faa5a]",
      calendar: "bg-[#e0772e]",
      files: "bg-[#3b82c4]",
      photos: "bg-[#8a5cc9]",
      mail: "bg-[#2f6fd0]",
      system: "bg-[#6b7280]",
      critical: "bg-danger",
    },
  }}
`;

const Picture = tiwi.view`
  shrink-0
  overflow-hidden
  rounded-md
  corner-continuous
`;

const Reply = tiwi(Row)`
  items-center
  gap-1.5
`;

const ReplyField = tiwi.view`
  grow
`;

//
// Component.
//

export const NotificationCard: FC<NotificationCardProps> = props => {
  const { notice, place, controls, motion, isAnnounced, focusRef, testID, onOpen, onClose, onAction, onPointerOver } = props;
  const [isReplying, setIsReplying] = useState(false);
  const [reply, setReply] = useState("");
  const source = SOURCES[notice.source];
  const act = (id: string) => (id === "reply" && notice.replyTo !== undefined ? setIsReplying(true) : onAction(id, undefined));
  const send = (text: string) => { if (text.trim()) onAction("reply", text.trim()); };

  return (
    <NoticeCard
      appName={source.name}
      title={notice.title}
      body={notice.body}
      time={notice.time}
      tile={
        <Tile role="none" $source={notice.isCritical ? "critical" : notice.source}>
          <Icon icon={notice.isCritical ? CRITICAL_ICON : source.icon} size={18} stroke={1.75} />
        </Tile>
      }
      actions={notice.actions}
      picture={notice.pictureSeed === undefined ? undefined : (
        <Picture role="none" style={{ w: PICTURE, h: PICTURE }}>
          <Poster w={PICTURE} h={PICTURE} seed={notice.pictureSeed} label="" />
        </Picture>
      )}
      footer={isReplying ? (
        <Reply role="none">
          <ReplyField role="none">
            <TextInput label={S.replyTo(notice.replyTo ?? notice.title)} value={reply} size="small" shouldAutoFocus testID={`${testID}-reply-field`} onChange={setReply} onSubmit={send} onCancel={() => setIsReplying(false)} />
          </ReplyField>
          <Button size="small" variant="primary" isDisabled={!reply.trim()} testID={`${testID}-send`} onPress={() => send(reply)}>{S.send}</Button>
        </Reply>
      ) : undefined}
      place={place}
      controls={controls}
      motion={motion}
      isAnnounced={isAnnounced}
      isCritical={!!notice.isCritical}
      isUnread={!!notice.isUnread}
      focusRef={focusRef}
      testID={testID}
      onOpen={onOpen}
      onClose={onClose}
      onAction={act}
      onPointerOver={onPointerOver}
    />
  );
};
