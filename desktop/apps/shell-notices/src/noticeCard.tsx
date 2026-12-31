// One notice, as a banner over the screen or as a row in the column the clock opens (the design:
// kit/design/notifications.md, section 15): a tile, the app's name and the time, the title, the
// body cut to a few lines, and its actions. One component for both, laid out exactly alike; only
// the material differs. The desktop's parts and the Desktop prototype draw it.
//
// A press on the card's text opens the notice; the close control and the actions sit beside it,
// never inside it, so that each is a button of its own for assistive technology and the keyboard.
// A notice with nothing to open is no button, and still takes the keyboard, for Delete.
//
// Hover, allowed for notifications by the owner (T203, a refinement of D62): the close control and
// the actions show in the card's corners, 10 pt from the border, only while the pointer is over the
// card or the keyboard is in it, over the text, which fades out under them; nothing moves. And the
// card tells its owner when the pointer is over it, so that a banner stays while it is read.
//
// A banner is announced when it appears: a polite status named by its app, title and text; a critical
// one an assertive alert. A press target says the text after its name. It never takes the keyboard by itself.
import { useEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { Button, Column, IconButton, Pressable, Row } from "@rouge-kit/components";
import { x } from "@rouge-kit/icons";
import { t, useLocale, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { cleaned } from "@rouge-kit/system";

//
// Types.
//

/** Where the card is drawn: floating over the screen, a notice in its own box on the black column,
 *  or a row of a list on the popup material (the prototype's older candidates). */
export type NoticeCardPlace = "banner" | "column" | "center";

/** When the close control and the actions show: under the pointer and with the keyboard, laid over
 *  the card (`hover`); laid over all the time, for a still picture (`shown`); or all the time,
 *  under the text (the older candidates). */
export type NoticeCardControls = "hover" | "shown" | "always";

/** How a notice comes and goes, on the standard's Appear with a blur (kit/docs/motion.md): leaving
 *  only (it was there with its list, which comes in as a whole), or both ways. */
export type NoticeCardMotion = "leaves" | "both";

export interface NoticeCardAction {
  readonly id: string;
  readonly label: Text;
}

//
// Constants.
//

/** The edge fade under the actions (pt), and the band of the text it applies to: its last two
 *  lines of 17 pt and the 2 pt between the title and the body. */
const FADE = 72;
const LAST_LINES = 36;

/** The actions' width before they are measured: about 7 pt a letter and a button's padding. */
const guessWidth = (actions: readonly NoticeCardAction[]) => actions.reduce((w, a) => w + String(a.label).length * 7 + 18, 0) + (actions.length - 1) * 6;

/** A paragraph that reads from right to left: its first letter is of a script that does. */
const RIGHT_TO_LEFT = /^\P{L}*(?=\p{L})[\u0590-\u08FF\uFB1D-\uFDFF\uFE70-\uFEFF\u{10800}-\u{10FFF}\u{1E800}-\u{1EFFF}]/u;

//
// Props.
//

interface NoticeCardProps {
  readonly appName: Text;
  readonly title: Text;
  readonly body: Text;
  /** When it came, as shown ("now", "9:30 AM"). */
  readonly time: Text;
  /** The 32 pt tile at the start: the app's icon, or the desktop's own glyph. */
  readonly tile: ReactNode;
  readonly actions: readonly NoticeCardAction[];
  /** A picture at the end. */
  readonly picture?: ReactNode;
  /** A field under the text, in place of the actions (a reply being written). */
  readonly footer?: ReactNode;
  readonly place: NoticeCardPlace;
  /** A banner in a surface of its own: what is behind it is the desktop, which the compositor blurs,
   *  as far as the card is painted (kit/docs/shell-surfaces.md, "The material"). Default: it is in a
   *  window, over the window's own picture (the prototypes). */
  readonly isOverDesktop?: boolean;
  readonly controls: NoticeCardControls;
  /** Default: at once. */
  readonly motion?: NoticeCardMotion;
  /** A banner announces itself; a row of a list does not. */
  readonly isAnnounced: boolean;
  readonly isCritical: boolean;
  /** Not seen yet: a dot before the time, in the column. */
  readonly isUnread: boolean;
  /** One the person cleared, shown again in the column: drawn dimmed, and its close control removes
   *  it for good. */
  readonly isCleared?: boolean;
  /** The keyboard is not on the card's surface, whatever has the focus in it. Default: not known. */
  readonly isKeyboardAway?: boolean;
  /** The text area, for the focus to be moved to. */
  readonly focusRef?: RefObject<HostNode | null>;
  readonly testID: string;
  /** A press on the text. Without it the notice is no button. */
  readonly onOpen?: () => void;
  /** The close control, and Delete: a banner leaves the screen, a row is cleared. */
  readonly onClose: () => void;
  readonly onAction: (id: string) => void;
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
    behind: {
      desktop: `
        bg-chrome
        translucent:bg-material
      `,
      window: `
        bg-material
        backdrop-material
      `,
    },
    critical: `
      border-danger
    `,
    cleared: `
      opacity-60
    `,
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

// The same for a notice that opens nothing: the keyboard reaches it, and no press does anything.
const Fact = tiwi(Row)`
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

// Three sizes, and room between them: the app's name and the time small (11 pt) above, then 4 pt,
// the title (13 pt, semibold), 2 pt, the body (13 pt), lines of 17 pt.
const Texts = tiwi(Column)`
  grow
  shrink
  min-w-0
  gap-1
`;

// The title and the body: under the actions, their last two lines fade.
const Lines = tiwi(Column)`
  gap-0.5
`;

const Header = tiwi(Row)`
  items-center
  gap-1.5

  ${{
    faded: `
      edge-fade-e-12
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

  ${{
    material: `
      text-secondary-material
    `,
  }}
`;

// Under the controls, the time and the unread mark give way to the close control whole, never
// cut through a glyph; they keep their room, so nothing moves.
const Time = tiwi.text`
  shrink-0
  text-[11px]
  leading-[14px]
  text-secondary

  ${{
    material: `
      text-secondary-material
    `,
    covered: `
      opacity-0
    `,
  }}
`;

// Two lines where a language needs them.
const Title = tiwi.text`
  text-[13px]
  leading-[17px]
  font-semibold
  line-clamp-2

  ${{
    critical: `
      text-danger
    `,
  }}
`;

// The body's lines: two in a banner and in the column (read at a glance), four in a list.
const Body = tiwi.text`
  text-[13px]
  leading-[17px]
  text-primary
  whitespace-normal

  ${{
    faded: `
      truncate-fade
    `,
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

// The actions, under the text and aligned with it.
const Actions = tiwi(Row)`
  flex-wrap
  gap-1.5
  ps-[42px]
`;

const Footer = tiwi.view`
  ps-[42px]
`;

// The controls under the pointer, in the card's corners, 10 pt from the border (the owner,
// 2026-12-23: "Buttons on hover should be placed relative to the notifications border."): the close
// control in the top end corner, over the time and the dot; the actions in the bottom end corner.
const OverTop = tiwi(Row)`
  absolute
  top-2.5
  end-2.5
  items-center
`;

const OverBottom = tiwi(Row)`
  absolute
  bottom-2.5
  end-2.5
  items-center
`;

const Bare = tiwi(Row)`
  items-center
  gap-1.5
`;

//
// Component.
//

export const NoticeCard: FC<NoticeCardProps> = props => {
  const {
    appName, title, body, time, tile, actions, picture, footer, place, isOverDesktop, controls, motion, isAnnounced, isCritical, isUnread, isCleared, isKeyboardAway,
    focusRef, testID,
    onOpen, onClose, onAction, onPointerOver,
  } = props;
  const [isOver, setIsOver] = useState(false);
  // The focus anywhere in the card: its body, an action, the close control.
  const [hasKeyboard, setHasKeyboard] = useState(false);
  // An app's words stand at the interface's start, as one line of them does in a list: a wrapped
  // line would stand by its own letters, so the title and the body could part. Such a paragraph is
  // embedded right to left behind a left-to-right mark: its letters and punctuation run as before.
  // (An isolate left the space at each wrap before the line.) A body placed so is cut with an
  // ellipsis: the renderer would fade the start of its last line.
  const isLeftToRight = useLocale().direction === "ltr";
  const isPlaced = (paragraph: string) => isLeftToRight && RIGHT_TO_LEFT.test(paragraph);
  const placed = (words: Text) => String(words).split("\n").map(line => (isPlaced(line) ? `\u200E\u202B${line}\u202C` : line)).join("\n");
  // As a reader is told it: an app's words, in which nothing breaks a line or turns the writing around.
  const words = cleaned(String(body));
  const role = !isAnnounced ? "listitem" : isCritical ? "alert" : "status";
  const isOverlaid = controls !== "always";
  const hasFooter = footer !== undefined;
  const isShown = controls !== "hover" || isOver || (hasKeyboard && !isKeyboardAway) || hasFooter;
  const hasActions = isShown && isOverlaid && !hasFooter && actions.length > 0;
  const isCovered = isShown && isOverlaid;
  // The actions' width, for the body's last line to fade clear of them: guessed, then measured.
  const actionsRef = useRef<HostNode | null>(null);
  const [actionsWidth, setActionsWidth] = useState(() => guessWidth(actions));
  useEffect(() => {
    const r = hasActions && actionsRef.current ? native.rect(actionsRef.current) : null;
    if (r && Math.abs(r[2] - actionsWidth) > 0.5) {
      setActionsWidth(r[2]);
    }
  }, [hasActions]);
  const bodyFade = hasActions
    ? { edge_fade: true, edge_fade_e: FADE, edge_fade_inset_e: actionsWidth + 4, edge_fade_band_e: LAST_LINES, edge_fade_band_from_e: "b" }
    : undefined;
  const keys = place === "banner" ? ["Escape", "Delete", "Backspace"] : ["Delete", "Backspace"];
  const onKey = (_e: KeyDownEvent) => onClose();
  // What a reader is told of a cleared one, and of its close control, which removes it.
  const name = isCleared
    ? t`${appName}: ${title}, cleared`
    : isAnnounced && words !== "" ? t`${appName}: ${title}. ${words}` : t`${appName}: ${title}`;
  const closeLabel = place === "banner" ? t`Close ${title}` : isCleared ? t`Delete ${title}` : t`Clear ${title}`;
  const contents = (
    <>
      {tile}
      <Texts role="none">
        <Header role="none" $faded={isCovered}>
          <AppName $material={place === "banner"}>{appName}</AppName>
          {place === "column" && isUnread ? <Unread role="none" testID={`${testID}-unread`} $covered={isCovered} /> : null}
          <Time $material={place === "banner"} $covered={isCovered}>{time}</Time>
        </Header>
        <Lines role="none" style={bodyFade}>
          <Title $critical={isCritical}>{placed(title)}</Title>
          {body === "" ? null : <Body $place={place} $faded={!String(body).split("\n").some(isPlaced)}>{placed(body)}</Body>}
        </Lines>
      </Texts>
      {picture}
    </>
  );
  const buttons = actions.map(a => (
    <Button key={a.id} size="small" testID={`${testID}-action-${a.id}`} onPress={() => onAction(a.id)}>{a.label}</Button>
  ));

  return (
    <Card
      isWindowMaterial={isOverDesktop}
      role={role}
      aria-label={name}
      focusable={false}
      takesPointer={place === "banner"}
      testID={testID}
      onHoverChange={(over: boolean) => {
        setIsOver(over);
        onPointerOver?.(over);
      }}
      onFocusWithin={setHasKeyboard}
      // Delete clears from anywhere in the card, its close control and actions too; but not while
      // a field is written in.
      keys={hasFooter ? undefined : keys}
      onKeyDown={hasFooter ? undefined : onKey}
      style={place === "banner" ? { transformOrigin: "top right" } : undefined}
      $place={place}
      $behind={place !== "banner" ? undefined : isOverDesktop ? "desktop" : "window"}
      $critical={isCritical}
      $cleared={isCleared}
      $motion={motion}
    >
      {onOpen ? (
        <Main ref={focusRef} label={isCleared ? t`Open ${appName}: ${title}, cleared` : t`Open ${appName}: ${title}`} description={words === "" ? undefined : words} testID={`${testID}-open`} onPress={onOpen} $reserved={!isOverlaid}>
          {contents}
        </Main>
      ) : (
        <Fact ref={focusRef} role="group" aria-label={t`${title}. ${body}`} focusable testID={`${testID}-open`} $reserved={!isOverlaid}>
          {contents}
        </Fact>
      )}
      {hasFooter ? <Footer role="none">{footer}</Footer> : null}
      {!hasFooter && !isOverlaid && actions.length > 0 ? <Actions role="none" testID={`${testID}-actions`}>{buttons}</Actions> : null}
      {isShown && !isOverlaid ? (
        <CloseSpot role="none" $tight={place === "column"}>
          <IconButton label={closeLabel} icon={x} size="small" isRound testID={`${testID}-close`} onPress={onClose} />
        </CloseSpot>
      ) : null}
      {hasActions ? (
        <OverBottom role="none" testID={`${testID}-actions`}>
          <Bare ref={actionsRef} role="none" measure>{buttons}</Bare>
        </OverBottom>
      ) : null}
      {isShown && isOverlaid ? (
        <OverTop role="none">
          <IconButton label={closeLabel} icon={x} size="small" isRound testID={`${testID}-close`} onPress={onClose} />
        </OverTop>
      ) : null}
    </Card>
  );
};
