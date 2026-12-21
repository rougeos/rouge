// One notification, as a banner over the screen or as a row of the notification center (T203).
// A tile with the app's icon, its name and the time, the title, the body cut to a few lines, a
// picture when it has one, and its actions as buttons. The card's text is one pressable area
// that opens the notice in its app; the close control and the actions sit beside it, never
// inside it, so that each is a button of its own for assistive technology and the keyboard.
//
// A banner is announced when it appears: a polite status named by its app and its title; a
// critical one (the desktop's own: battery, disk full) an assertive alert. It never takes the
// focus: the keyboard reaches it by the desktop's key (notificationCenter.tsx says which), and
// its parts are reached by Tab from there.
//
// Hover, allowed for notifications by the owner (T203, a refinement of D62), is used twice here,
// each also reachable without a pointer: (1) the controls (the close control and the notice's
// own actions) show only while the pointer is over the card or the keyboard is in it
// (`controls: "hover"`, the owner's choice of 2026-12-21: "All controls show only on hover, but
// without dropdown like the macos notifications (too much clicks)"), so every action is one press
// once shown, never behind a menu; (2) the card tells its owner when the pointer is over it
// (`onPointerOver`), so that a banner stays while it is being read or reached for.
import { useEffect, useRef, useState, type FC, type RefObject } from "react";
import { tiwi } from "@rouge-kit/style";
import type { HostNode, KeyDownEvent } from "@rouge-kit/react";
import { x } from "@rouge-kit/icons";
import { Button, Column, Icon, IconButton, Row, TextInput, pressable, useForced } from "@rouge-kit/components";
import { CRITICAL_ICON, SOURCES, type Notice } from "./notifications.ts";
import { strings } from "./strings.ts";
import { Poster } from "../materials/poster.tsx";

//
// Types.
//

/** Where the card is drawn: floating over the screen, a row of a center's list on its material,
 *  or a notice straight on the black column (T225: no card, separated by space and type). */
export type NotificationCardPlace = "banner" | "center" | "column";

/** When the controls (the close control and the actions) show: always, or only under the pointer
 *  and while the keyboard is in the card. */
export type NotificationCardControls = "always" | "hover";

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
  /** The column's notices under their app's name (T225): no tile and no app name of their own,
   *  the time beside the title. */
  readonly isSourceHidden?: boolean;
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

const Card = tiwi(Column)`
  relative
  gap-2
  p-3
  rounded-2xl
  corner-continuous
  text-primary

  ${{
    place: {
      banner: `
        w-[360px]
        bg-frosted-2
        backdrop-blur-popup
        border-hairline
        border-line-1
        shadow-menu
      `,
      center: `
        w-full
        bg-fill-1
        border-hairline
        border-line-0
      `,
      column: `
        w-full
        py-1
        ps-3
        pe-0
        rounded-none
      `,
    },
    critical: `
      border-danger
    `,
  }}
`;

const Main = tiwi(Row)`
  items-start
  gap-2.5
  pe-6
  rounded-lg
  corner-continuous
`;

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

const Texts = tiwi(Column)`
  grow
  shrink
  min-w-0
`;

const Header = tiwi(Row)`
  items-center
  gap-1.5
`;

const AppName = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

const Time = tiwi.text`
  shrink-0
  text-xs
  text-tertiary
`;

const TitleLine = tiwi(Row)`
  items-center
  gap-1.5
`;

const Title = tiwi.text`
  grow
  shrink
  min-w-0
  text-xs
  font-semibold
  truncate

  ${{
    critical: `
      text-danger
    `,
  }}
`;

// The body's lines: two in a banner (read at a glance), four in the center (read at leisure);
// the whole text is in the app.
const Body = tiwi.text`
  text-xs
  text-primary
  whitespace-normal

  ${{
    place: {
      banner: `
        line-clamp-2
      `,
      center: `
        line-clamp-4
      `,
      column: `
        line-clamp-4
        text-secondary
      `,
    },
  }}
`;

// Not yet seen (T225's column): a dot in the start gutter, level with the first line.
const Unread = tiwi.view`
  absolute
  top-[9px]
  start-0
  size-1.5
  rounded-full
  bg-accent
`;

const Picture = tiwi.view`
  shrink-0
  overflow-hidden
  rounded-md
  corner-continuous
`;

const CloseSpot = tiwi.view`
  absolute
  top-2
  end-2

  ${{
    tight: `
      top-0.5
      end-0
    `,
  }}
`;

// The actions, under the text and aligned with it (with no tile, with the card's start).
const Actions = tiwi(Row)`
  flex-wrap
  gap-1.5
  ps-[42px]

  ${{
    flush: `
      ps-0
    `,
  }}
`;

const Reply = tiwi(Row)`
  items-center
  gap-1.5
  ps-[42px]

  ${{
    flush: `
      ps-0
    `,
  }}
`;

const ReplyField = tiwi.view`
  grow
`;

//
// Component.
//

export const NotificationCard: FC<NotificationCardProps> = props => {
  const { notice, place, controls, isSourceHidden, isAnnounced, focusRef, testID, onOpen, onClose, onAction, onPointerOver } = props;
  const [isOver, setIsOver] = useState(false);
  const [hasKeyboard, setHasKeyboard] = useState(false);
  const [isReplying, setIsReplying] = useState(false);
  // The keyboard leaving one control of the card for another: the blur comes before the focus,
  // so the controls are kept until the next turn, and stay if the focus is still in the card.
  const leaving = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(leaving.current), []);
  const [reply, setReply] = useState("");
  const forced = useForced(undefined);
  const source = SOURCES[notice.source];
  const name = S.named(source.name, notice.title);
  const role = !isAnnounced ? "listitem" : notice.isCritical ? "alert" : "status";
  const isShown = controls === "always" || isOver || hasKeyboard || isReplying;
  const act = (id: string) => (id === "reply" && notice.replyTo !== undefined ? setIsReplying(true) : onAction(id, undefined));
  const send = (text: string) => { if (text.trim()) onAction("reply", text.trim()); };
  // From the keyboard: Delete clears a row or closes a banner; Escape also closes a banner (in
  // the center, Escape closes the center).
  const onMainKey = (_e: KeyDownEvent) => onClose();

  return (
    <Card
      role={role}
      aria-label={name}
      focusable={false}
      testID={testID}
      onHoverChange={(over: boolean) => { setIsOver(over); onPointerOver?.(over); }}
      onFocus={() => { clearTimeout(leaving.current); setHasKeyboard(true); }}
      onBlur={() => { clearTimeout(leaving.current); leaving.current = setTimeout(() => setHasKeyboard(false), 0); }}
      $place={place}
      $critical={!!notice.isCritical}
    >
      <Main
        ref={focusRef}
        {...pressable({ onPress: onOpen, label: S.open(source.name, notice.title), testID: `${testID}-open` }, forced)}
        keys={place === "banner" ? ["Escape", "Delete", "Backspace"] : ["Delete", "Backspace"]}
        onKeyDown={onMainKey}
      >
        {isSourceHidden ? null : (
          <Tile role="none" $source={notice.isCritical ? "critical" : notice.source}>
            <Icon icon={notice.isCritical ? CRITICAL_ICON : source.icon} size={18} stroke={1.75} />
          </Tile>
        )}
        <Texts role="none">
          {isSourceHidden ? null : (
            <Header role="none">
              <AppName>{source.name}</AppName>
              <Time>{notice.time}</Time>
            </Header>
          )}
          <TitleLine role="none">
            <Title $critical={!!notice.isCritical}>{notice.title}</Title>
            {isSourceHidden ? <Time>{notice.time}</Time> : null}
          </TitleLine>
          <Body $place={place}>{notice.body}</Body>
        </Texts>
        {notice.pictureSeed === undefined ? null : (
          <Picture role="none" style={{ w: PICTURE, h: PICTURE }}>
            <Poster w={PICTURE} h={PICTURE} seed={notice.pictureSeed} label="" />
          </Picture>
        )}
      </Main>
      {place === "column" && notice.isUnread ? <Unread role="none" testID={`${testID}-unread`} /> : null}
      {isReplying ? (
        <Reply role="none" $flush={isSourceHidden}>
          <ReplyField role="none">
            <TextInput label={S.replyTo(notice.replyTo ?? notice.title)} value={reply} size="small" shouldAutoFocus testID={`${testID}-reply-field`} onChange={setReply} onSubmit={send} onCancel={() => setIsReplying(false)} />
          </ReplyField>
          <Button size="small" variant="primary" isDisabled={!reply.trim()} testID={`${testID}-send`} onPress={() => send(reply)}>{S.send}</Button>
        </Reply>
      ) : notice.actions.length === 0 || !isShown ? null : (
        <Actions role="none" $flush={isSourceHidden} testID={`${testID}-actions`}>
          {notice.actions.map(a => (
            <Button key={a.id} size="small" testID={`${testID}-action-${a.id}`} onPress={() => act(a.id)}>{a.label}</Button>
          ))}
        </Actions>
      )}
      {isShown ? (
        <CloseSpot role="none" $tight={place === "column"}>
          <IconButton label={place === "banner" ? S.close(notice.title) : S.clearOne(notice.title)} icon={x} size="small" isRound testID={`${testID}-close`} onPress={onClose} />
        </CloseSpot>
      ) : null}
    </Card>
  );
};
