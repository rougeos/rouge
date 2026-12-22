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
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { x } from "@rouge-kit/icons";
import { Button, Column, Icon, IconButton, Pressable, Row, TextInput } from "@rouge-kit/components";
import { CRITICAL_ICON, SOURCES, type Notice } from "./notifications.ts";
import { strings } from "./strings.ts";
import { Poster } from "../materials/poster.tsx";

//
// Types.
//

/** Where the card is drawn: floating over the screen, a row of a center's list on its material,
 *  or a notice in its own box on the black column (T225; the owner, 2026-12-21: "The
 *  notifications themselves should have their background and box around, not directly the black
 *  background. It's the sections that I didn't want to have their own box."). A banner and a
 *  notice of the column are laid out exactly alike, only their material differs (the owner: "The
 *  goal is that the notification layout is 100% the same in notification center and when showed
 *  standalone. Which is why we won't allow resizing this panel."). */
export type NotificationCardPlace = "banner" | "center" | "column";

/** When the controls (the close control and the actions) show: always, under the text; or only
 *  under the pointer and while the keyboard is in the card, laid over the card's end (`hover`);
 *  or laid over as under the pointer, for a still picture (`shown`). */
export type NotificationCardControls = "always" | "hover" | "shown";

/** How the text gives way under the controls laid over it: the system's edge fade, an alpha fade
 *  of the text itself, right over a see-through banner (`edge`, T315); or the first stand-in, a
 *  ramp in the card's color laid over the text (`ramp`), kept one iteration to compare. */
export type NotificationCardFade = "edge" | "ramp";

//
// Constants.
//

const S = strings.notifications;

const PICTURE = 48;

/** The edge fade under the actions (pt): its length, and the band of the text it applies to (its
 *  last two lines of 17 pt and the 2 pt between the title and the body). The header's, under the
 *  close control, is in its style: 24 pt long, clear for the last 24 pt (the control's 20 and a
 *  4 pt gap). */
const FADE = 24;
const LAST_LINES = 36;

/** The actions' width before they are measured: about 7 pt a letter and a button's padding. */
const guessWidth = (labels: readonly string[]) => labels.reduce((w, l) => w + l.length * 7 + 18, 0) + (labels.length - 1) * 6;

//
// Props.
//

interface NotificationCardProps {
  readonly notice: Notice;
  readonly place: NotificationCardPlace;
  readonly controls: NotificationCardControls;
  /** How the text gives way under the controls laid over it. Default: the edge fade. */
  readonly fade?: NotificationCardFade;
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
        w-[360px]
        bg-surface-2
      `,
    },
    critical: `
      border-danger
    `,
  }}
`;

// A Row that presses: Row's own classes, then its own. With the controls always there, room is
// kept at its end for the close control; under the pointer, they lie over its end instead.
const Main = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-start
  gap-3
  rounded-lg
  corner-continuous

  ${{
    reserved: `
      pe-6
    `,
  }}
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

// Three sizes, and room between them (the owner, 2026-12-22: "The various texts need more space in
// between them. Is it just one font size?"): the app's name and the time small (11 pt) above,
// then 4 pt, the title (13 pt, semibold), 2 pt, the body (13 pt), lines of 17 pt.
const Texts = tiwi(Column)`
  grow
  shrink
  min-w-0
  gap-1
`;

// The title and the body: under the actions, its last two lines fade (the owner: "Maybe fade two
// lines like macOS does?").
const Lines = tiwi(Column)`
  gap-0.5
`;

const Header = tiwi(Row)`
  items-center
  gap-1.5

  ${{
    faded: `
      edge-fade-e-6
      edge-fade-inset-e-6
    `,
  }}
`;

const AppName = tiwi.text`
  grow
  shrink
  min-w-0
  text-[11px]
  leading-[14px]
  font-medium
  text-secondary
  truncate
`;

// Under the controls, the time and the unread mark give way to the close control whole, never
// cut through a glyph; they keep their room, so nothing moves.
const Time = tiwi.text`
  shrink-0
  text-[11px]
  leading-[14px]
  text-tertiary

  ${{
    covered: `
      opacity-0
    `,
  }}
`;

const TitleLine = tiwi(Row)`
  items-center
  gap-1.5
`;

const Title = tiwi.text`
  grow
  shrink
  min-w-0
  text-[13px]
  leading-[17px]
  font-semibold
  truncate

  ${{
    critical: `
      text-danger
    `,
  }}
`;

// The body's lines: two in a banner and in the column, alike (read at a glance), four in the
// older center's list; the whole text is in the app.
const Body = tiwi.text`
  text-[13px]
  leading-[17px]
  text-primary
  whitespace-normal
  truncate-fade

  ${{
    place: {
      banner: `
        line-clamp-2
      `,
      center: `
        line-clamp-4
      `,
      column: `
        line-clamp-2
      `,
    },
  }}
`;

// Not yet seen (the column): a dot before the time, in the header's own line, so that the
// layout is the banner's.
const Unread = tiwi.view`
  shrink-0
  size-1.5
  rounded-full
  bg-accent

  ${{
    covered: `
      opacity-0
    `,
  }}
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

// The controls under the pointer (the owner, 2026-12-21: "The controls on hover shouldn't change
// the layout. Let's have them be on the right, and have them fade the last line of text to their
// left."; then, 2026-12-22: "The button placement doesn't work. Maybe fade two lines like macOS
// does?"): laid over the card's end, in its padding's line (12 pt from the end): the close control
// centered on the header's line (14 pt, over the time), the actions centered on the text's last
// two lines (36 pt), which fade out under them. Nothing under them moves. The controls are 20 pt
// tall: the close control's top 9 pt from the card's top, the actions' bottom 20 pt from its
// bottom (12 of padding and the 8 by which the two lines are taller than a control).
const OverTop = tiwi(Row)`
  absolute
  top-[9px]
  end-3
  items-center
`;

const OverBottom = tiwi(Row)`
  absolute
  bottom-5
  end-3
  items-center
`;

const Ramp = tiwi.view`
  self-stretch
  w-8

  ${{
    place: {
      banner: `
        bg-linear-to-r
        from-frosted-2/0
        to-frosted-2
      `,
      center: `
        bg-linear-to-r
        from-frosted-2/0
        to-frosted-2
      `,
      column: `
        bg-linear-to-r
        from-surface-2/0
        to-surface-2
      `,
    },
  }}
`;

const Cover = tiwi(Row)`
  items-center
  gap-1.5

  ${{
    place: {
      banner: `bg-frosted-2`,
      center: `bg-frosted-2`,
      column: `bg-surface-2`,
    },
  }}
`;

// With the edge fade, the controls sit on nothing of their own: the text under them is faded out.
const Bare = tiwi(Row)`
  items-center
  gap-1.5
`;

//
// Component.
//

export const NotificationCard: FC<NotificationCardProps> = props => {
  const { notice, place, controls, fade = "edge", isSourceHidden, isAnnounced, focusRef, testID, onOpen, onClose, onAction, onPointerOver } = props;
  const [isOver, setIsOver] = useState(false);
  // The focus anywhere in the card: its body, an action, the close control.
  const [hasKeyboard, setHasKeyboard] = useState(false);
  const [isReplying, setIsReplying] = useState(false);
  const [reply, setReply] = useState("");
  const source = SOURCES[notice.source];
  const name = S.named(source.name, notice.title);
  const role = !isAnnounced ? "listitem" : notice.isCritical ? "alert" : "status";
  const isOverlaid = controls !== "always";
  const isShown = controls !== "hover" || isOver || hasKeyboard || isReplying;
  const hasActions = isShown && isOverlaid && !isReplying && notice.actions.length > 0;
  const isCovered = isShown && isOverlaid;
  const isEdge = isOverlaid && fade === "edge";
  // The actions' width, for the body's last line to fade clear of them: guessed, then measured.
  const actionsRef = useRef<HostNode | null>(null);
  const [actionsWidth, setActionsWidth] = useState(() => guessWidth(notice.actions.map(a => a.label)));
  useEffect(() => {
    const r = hasActions && actionsRef.current ? native.rect(actionsRef.current) : null;
    if (r && Math.abs(r[2] - actionsWidth) > 0.5) setActionsWidth(r[2]);
  }, [hasActions]);
  const bodyFade = isEdge && hasActions
    ? { edge_fade: true, edge_fade_e: FADE, edge_fade_inset_e: actionsWidth + 4, edge_fade_band_e: LAST_LINES, edge_fade_band_from_e: "b" }
    : undefined;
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
      onFocusWithin={setHasKeyboard}
      $place={place}
      $critical={!!notice.isCritical}
    >
      <Main
        ref={focusRef}
        label={S.open(source.name, notice.title)}
        keys={place === "banner" ? ["Escape", "Delete", "Backspace"] : ["Delete", "Backspace"]}
        testID={`${testID}-open`}
        onPress={onOpen}
        onKeyDown={onMainKey}
        $reserved={!isOverlaid}
      >
        {isSourceHidden ? null : (
          <Tile role="none" $source={notice.isCritical ? "critical" : notice.source}>
            <Icon icon={notice.isCritical ? CRITICAL_ICON : source.icon} size={18} stroke={1.75} />
          </Tile>
        )}
        <Texts role="none">
          {isSourceHidden ? null : (
            <Header role="none" $faded={isEdge && isShown}>
              <AppName>{source.name}</AppName>
              {place === "column" && notice.isUnread ? <Unread role="none" testID={`${testID}-unread`} $covered={isCovered} /> : null}
              <Time $covered={isCovered}>{notice.time}</Time>
            </Header>
          )}
          <Lines role="none" style={bodyFade}>
            <TitleLine role="none">
              <Title $critical={!!notice.isCritical}>{notice.title}</Title>
              {isSourceHidden ? <Time $covered={isCovered}>{notice.time}</Time> : null}
            </TitleLine>
            <Body $place={place}>{notice.body}</Body>
          </Lines>
        </Texts>
        {notice.pictureSeed === undefined ? null : (
          <Picture role="none" style={{ w: PICTURE, h: PICTURE }}>
            <Poster w={PICTURE} h={PICTURE} seed={notice.pictureSeed} label="" />
          </Picture>
        )}
      </Main>
      {isReplying ? (
        <Reply role="none" $flush={isSourceHidden}>
          <ReplyField role="none">
            <TextInput label={S.replyTo(notice.replyTo ?? notice.title)} value={reply} size="small" shouldAutoFocus testID={`${testID}-reply-field`} onChange={setReply} onSubmit={send} onCancel={() => setIsReplying(false)} />
          </ReplyField>
          <Button size="small" variant="primary" isDisabled={!reply.trim()} testID={`${testID}-send`} onPress={() => send(reply)}>{S.send}</Button>
        </Reply>
      ) : notice.actions.length === 0 || !isShown || isOverlaid ? null : (
        <Actions role="none" $flush={isSourceHidden} testID={`${testID}-actions`}>
          {notice.actions.map(a => (
            <Button key={a.id} size="small" testID={`${testID}-action-${a.id}`} onPress={() => act(a.id)}>{a.label}</Button>
          ))}
        </Actions>
      )}
      {isShown && !isOverlaid ? (
        <CloseSpot role="none" $tight={place === "column"}>
          <IconButton label={place === "banner" ? S.close(notice.title) : S.clearOne(notice.title)} icon={x} size="small" isRound testID={`${testID}-close`} onPress={onClose} />
        </CloseSpot>
      ) : null}
      {hasActions ? (
        <OverBottom role="none" testID={`${testID}-actions`}>
          {isEdge ? (
            <Bare ref={actionsRef} role="none" measure>
              {notice.actions.map(a => (
                <Button key={a.id} size="small" testID={`${testID}-action-${a.id}`} onPress={() => act(a.id)}>{a.label}</Button>
              ))}
            </Bare>
          ) : (
            <>
              <Ramp role="none" $place={place} />
              <Cover role="none" $place={place}>
                {notice.actions.map(a => (
                  <Button key={a.id} size="small" testID={`${testID}-action-${a.id}`} onPress={() => act(a.id)}>{a.label}</Button>
                ))}
              </Cover>
            </>
          )}
        </OverBottom>
      ) : null}
      {isShown && isOverlaid ? (
        <OverTop role="none">
          {isEdge ? null : <Ramp role="none" $place={place} />}
          {isEdge ? (
            <IconButton label={place === "banner" ? S.close(notice.title) : S.clearOne(notice.title)} icon={x} size="small" isRound testID={`${testID}-close`} onPress={onClose} />
          ) : (
            <Cover role="none" $place={place}>
              <IconButton label={place === "banner" ? S.close(notice.title) : S.clearOne(notice.title)} icon={x} size="small" isRound testID={`${testID}-close`} onPress={onClose} />
            </Cover>
          )}
        </OverTop>
      ) : null}
    </Card>
  );
};
