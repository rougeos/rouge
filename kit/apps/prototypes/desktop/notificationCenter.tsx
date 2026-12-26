// The notification center (T203): the notices that have arrived and not been opened or cleared,
// newest first, grouped by app, with Do Not Disturb. Three candidates are put to the owner
// (notificationCenter.canvas.tsx):
// - `side`: a floating panel at the screen's end, the height of the screen under the menu bar,
//   opened from the clock (macOS since 2020, Windows 11, KDE's at the bar's end).
// - `middle`: a panel under the middle of the menu bar holding the list beside a month and the
//   day's events, opened from the clock (GNOME).
// - `controls`: the side panel with T193's quick controls above the list, opened from the
//   clock, for the case the owner picks a gathered panel there (Windows 11 and GNOME gather the
//   controls in a panel of their own; this puts the two in one).
// - `column`: the controls and the list on the black beside the cropped desktop (T225), the
//   owner's choice of 2026-12-21, always in the dark treatment (as the bar): the sections (the
//   Control Center, the headings, an app's name) straight on the black with no box, each notice
//   in a box of its own; `noticeLook` says whether each notice keeps its app's tile or sits under
//   its app's name.
// It is drawn on the popup material (bg-material over backdrop-material, a hairline, the menu
// shadow), and appears and goes without motion. A group of two or more notices from one app shows
// the newest, with a button for the others; its header clears the group. Clear All clears
// everything. Nothing in it changes on hover except a row's controls (its close control and its
// actions) when that is chosen (notificationCard.tsx).
import { useEffect, useState, type FC, type ReactNode, type RefObject } from "react";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, x } from "@rouge-kit/icons";
import { Button, Column, Icon, IconButton, Row, Slider, Switch } from "@rouge-kit/components";
import { NotificationCard, type NotificationCardControls, type NotificationCardMotion } from "./notificationCard.tsx";
import { SOURCES, bySource, type Notice, type NoticeSource } from "./notifications.ts";
import { strings } from "./strings.ts";

//
// Types.
//

export type NotificationCenterDesign = "side" | "middle" | "controls" | "column";

/** How a notice reads on the black (T225): with its app's tile, as a banner; or under its
 *  app's name, which heads every app's notices. */
export type NotificationNoticeLook = "tiles" | "under-app";

//
// Constants.
//

const S = strings.notifications;

// January 2026 from Sunday: the 1st is a Thursday; the fixture's today is the 15th.
const DAYS: (number | undefined)[] = [...Array.from({ length: 4 }, () => undefined), ...Array.from({ length: 31 }, (_, i) => i + 1)];
const TODAY = 15;

const EVENTS: { readonly time: string; readonly title: string; readonly calendar: "work" | "home" }[] = [
  { time: "5:00 PM", title: "Design review", calendar: "work" },
  { time: "7:30 PM", title: "Dinner with Ana", calendar: "home" },
];

//
// Props.
//

interface NotificationCenterProps {
  readonly design: NotificationCenterDesign;
  /** The column only (T225): the controls above the list; otherwise the list above the controls. */
  readonly isControlsFirst?: boolean;
  readonly notices: readonly Notice[];
  /** The apps whose group is open (all its notices shown). */
  readonly openSources: readonly NoticeSource[];
  readonly isDoNotDisturb: boolean;
  /** When a notice's controls (its close control and its actions) show. */
  readonly noticeControls: NotificationCardControls;
  /** How long a notice's text fades beside its actions, in points. Default: the card's. */
  readonly noticeFade?: number;
  /** The column only: its notices come and go on the standard motion, and the rest closes the gap.
   *  Default: at once. */
  readonly isAnimated?: boolean;
  /** The column only: its notices also blur as they fade in and out. Default: they fade alone. */
  readonly isBlurred?: boolean;
  /** The column only (T225); the other designs have tiles. */
  readonly noticeLook?: NotificationNoticeLook;
  /** The column only: the Control Center (quickControls.tsx, T203) in place of the rows of
   *  switches and sliders the other designs show. */
  readonly quickControls?: ReactNode;
  /** The panel's height, in points (the list scrolls inside it). */
  readonly height: number;
  readonly testID: string;
  /** The column only (T225): the panel itself takes the focus when it opens (it is not an
   *  overlay, which would move it), and Escape inside it asks it to close. */
  readonly focusRef?: RefObject<HostNode | null>;
  readonly onEscape?: () => void;
  readonly onOpen: (id: string) => void;
  readonly onClear: (id: string) => void;
  readonly onClearGroup: (source: NoticeSource) => void;
  readonly onClearAll: () => void;
  readonly onToggleGroup: (source: NoticeSource) => void;
  readonly onDoNotDisturb: (isOn: boolean) => void;
  readonly onAction: (id: string, action: string, reply: string | undefined) => void;
}

interface ColumnGroupProps {
  readonly source: NoticeSource;
  readonly notices: readonly Notice[];
  readonly isOpen: boolean;
  readonly motion: NotificationCardMotion;
  readonly isBlurred: boolean;
  readonly testID: string;
  readonly card: (notice: Notice, motion: NotificationCardMotion) => ReactNode;
  readonly onToggle: () => void;
}

interface ColumnListProps {
  readonly notices: readonly Notice[];
  readonly openSources: readonly NoticeSource[];
  readonly motion: NotificationCardMotion;
  readonly isBlurred: boolean;
  readonly testID: string;
  readonly card: (notice: Notice, motion: NotificationCardMotion) => ReactNode;
  readonly onToggleGroup: (source: NoticeSource) => void;
}

//
// Style.
//

const Panel = tiwi(Row)`
  items-stretch
  gap-4
  p-3
  rounded-[18px]
  corner-continuous
  text-primary

  ${{
    design: {
      side: `
        w-[384px]
        bg-material
        backdrop-material
        border-hairline
        border-line-1
        shadow-menu
      `,
      middle: `
        w-[744px]
        bg-material
        backdrop-material
        border-hairline
        border-line-1
        shadow-menu
      `,
      controls: `
        w-[384px]
        bg-material
        backdrop-material
        border-hairline
        border-line-1
        shadow-menu
      `,
      column: `
        w-full
        p-0
        rounded-none
        bg-black
      `,
    },
  }}
`;

// In the column, what a notice pushes as it comes or goes follows on the standard's Resize.
const ListSide = tiwi(Column)`
  gap-2
  min-h-0

  ${{
    design: {
      side: `grow`,
      middle: `w-[420px]`,
      controls: `grow`,
      column: `
        grow
        gap-1
      `,
    },
    moves: `
      motion-resize
    `,
  }}
`;

// Around the moving list, still: a box that moves lends its spring to those beside it, and the
// level bars above would trail the pointer.
const ListPlace = tiwi(Column)`
  grow
`;

// On the black, every line starts after the notices' gutter (their unread mark): `$gutter`.
const Heading = tiwi(Row)`
  items-center
  justify-between
  h-7
  ps-1

  ${{
    gutter: `
      ps-0
    `,
  }}
`;

const HeadingText = tiwi.text`
  text-sm
  font-semibold
`;

const Scroller = tiwi.scroll`
  grow
  min-h-0
`;

// The column: one scroll the panel's whole height, the controls and the notices in it (the owner,
// 2026-12-21: "The scroll area is going to be the full height of the black side panel, side just
// the notifications. With a scrollfade effect, and bounce allowed even when there aren't many
// notifications.").
const ColumnScroller = tiwi.scroll`
  grow
  min-h-0
  scroll-fade
  bounce-always-y
`;

// Inside it, 16 pt each side: the 360 pt notices, as wide as a banner, and the tiles in line.
const ColumnStack = tiwi(Column)`
  gap-3
  px-4
  pt-2
  pb-4
`;

// On the black, each notice in its own box (the owner, 2026-12-21), the boxes in line with the
// Control Center's tiles; the sections (the headings, an app's name) have none.
const Items = tiwi(Column)`
  gap-2

  ${{
    spaced: `
      gap-3
    `,
    motion: {
      leaves: `
        exit-scale
      `,
      both: `
        enter-scale
        exit-scale
      `,
    },
    blurred: `
      blur-fade
    `,
  }}
`;

const Group = tiwi(Column)`
  gap-1.5

  ${{
    motion: {
      leaves: `
        exit-scale
      `,
      both: `
        enter-scale
        exit-scale
      `,
    },
    blurred: `
      blur-fade
    `,
  }}
`;

// In the column, a group has no header of its own (the owner, 2026-12-23: "I don't understand the
// categories headers for notifications. One says "Notifications", the other "messages"?"):
// each notice already names its app; a group is its newest notice, held 6 pt from the others in
// the group against 12 pt between groups, and under it the button that shows the rest.
const GroupMore = tiwi(Row)`
  justify-end

  ${{
    leaves: `
      exit-scale
    `,
    blurred: `
      blur-fade
    `,
  }}
`;

const GroupHeader = tiwi(Row)`
  items-center
  gap-1
  h-6
  ps-1

  ${{
    gutter: `
      ps-0
      gap-1.5
    `,
  }}
`;

// The app's mark before its name, when the notices sit under it (`under-app`).
const SourceMark = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-[18px]
  rounded-[5px]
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
    },
  }}
`;

const GroupName = tiwi.text`
  grow
  text-xs
  font-semibold
  text-secondary
`;

const Empty = tiwi(Column)`
  items-center
  justify-center
  grow
  gap-1
  py-10

  ${{
    comes: `
      enter-scale
      exit-scale
    `,
    blurred: `
      blur-fade
    `,
  }}
`;

const EmptyText = tiwi.text`
  text-sm
  text-tertiary
`;

const Footer = tiwi(Row)`
  items-center
  justify-between
  shrink-0
  pt-2
  ps-1
  border-t-hairline
  border-line-1

  ${{
    gutter: `
      ps-0
    `,
  }}
`;

const Quiet = tiwi.text`
  text-xs
  text-secondary
`;

// The quick controls: on the panel's own material, a hairline under them; or straight on the
// black (the column), set off from the notices by space.
const Controls = tiwi(Column)`
  shrink-0
  gap-2

  ${{
    look: {
      inset: `
        px-1
        pb-3
        border-b-hairline
        border-line-1
      `,
      black: `
        pb-3
      `,
    },
  }}
`;

const ControlRow = tiwi(Row)`
  items-center
  justify-between
  h-6
`;

const ControlName = tiwi.text`
  text-xs
`;

// A row's value beside its name, before the switch at the end.
const RowValue = tiwi.text`
  grow
  ps-2
  text-xs
  text-secondary
`;

const SliderRow = tiwi(Column)`
  gap-1
`;

const Calendar = tiwi(Column)`
  w-[276px]
  gap-3
  ps-4
  border-l-hairline
  border-line-1
`;

const DateLine = tiwi.text`
  text-sm
  font-semibold
  pt-1
`;

const MonthRow = tiwi(Row)`
  items-center
  justify-between
`;

const MonthName = tiwi.text`
  text-xs
  font-semibold
`;

const Grid = tiwi(Row)`
  flex-wrap
  w-[252px]
`;

const Day = tiwi.view`
  flex
  items-center
  justify-center
  size-9
`;

const DayNumber = tiwi.view`
  flex
  items-center
  justify-center
  size-7
  rounded-full

  ${{
    today: `
      bg-accent
    `,
  }}
`;

const DayText = tiwi.text`
  text-xs

  ${{
    look: {
      weekday: `
        text-tertiary
      `,
      day: `
        text-primary
      `,
      today: `
        text-accent-ink
        font-semibold
      `,
    },
  }}
`;

const Event = tiwi(Row)`
  items-center
  gap-2
  h-7
  px-2
  rounded-lg
  corner-continuous
  bg-fill-1
`;

const EventMark = tiwi.view`
  w-1
  h-4
  rounded-full

  ${{
    calendar: {
      work: `bg-[#e0772e]`,
      home: `bg-[#3faa5a]`,
    },
  }}
`;

const Stack = tiwi(Column)`
  grow
  gap-3
`;

const MonthButtons = tiwi(Row)`
  gap-1
`;

const Events = tiwi(Column)`
  gap-1
`;

const EventTime = tiwi.text`
  w-[60px]
  text-xs
  text-secondary
`;

const EventTitle = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

/** False while what holds it comes in, true after: what is there from the start comes in with the
 *  whole, and only what is added later has an entrance of its own. */
const useIsSettled = (): boolean => {
  const [isSettled, setIsSettled] = useState(false);
  useEffect(() => setIsSettled(true), []);
  return isSettled;
};

/** One app's notices in the column: the newest, or all of them, and the button that shows the rest. */
const ColumnGroup: FC<ColumnGroupProps> = props => {
  const { source, notices, isOpen, motion, isBlurred, testID, card, onToggle } = props;
  const isSettled = useIsSettled();
  const name = SOURCES[source].name;
  const hasMore = notices.length > 1;
  const cardMotion = motion === "none" ? "none" : isSettled ? "both" : "leaves";

  return (
    <Group role={hasMore ? "group" : "none"} aria-label={hasMore ? S.groupOf(name, notices.length) : undefined} testID={hasMore ? testID : undefined} $motion={motion === "none" ? undefined : motion} $blurred={isBlurred}>
      {(isOpen ? notices : notices.slice(0, 1)).map(n => card(n, cardMotion))}
      {hasMore ? (
        <GroupMore role="none" $leaves={motion !== "none"} $blurred={isBlurred}>
          <Button size="small" variant="light" testID={`${testID}-toggle`} onPress={onToggle}>
            {isOpen ? S.showLess : S.moreFrom(name, notices.length - 1)}
          </Button>
        </GroupMore>
      ) : null}
    </Group>
  );
};

/** The column's list: every app's notices, newest first. */
const ColumnList: FC<ColumnListProps> = props => {
  const { notices, openSources, motion, isBlurred, testID, card, onToggleGroup } = props;
  const isSettled = useIsSettled();

  return (
    <Items role="list" aria-label={S.notifications} testID={`${testID}-list`} $spaced $motion={motion === "none" ? undefined : motion} $blurred={isBlurred}>
      {bySource(notices).map(g => (
        <ColumnGroup
          key={g.source}
          source={g.source}
          notices={g.notices}
          isOpen={openSources.includes(g.source)}
          motion={motion === "none" ? "none" : isSettled ? "both" : "leaves"}
          isBlurred={isBlurred}
          testID={`${testID}-group-${g.source}`}
          card={card}
          onToggle={() => onToggleGroup(g.source)}
        />
      ))}
    </Items>
  );
};

export const NotificationCenter: FC<NotificationCenterProps> = props => {
  const { design, isControlsFirst = true, notices, openSources, isDoNotDisturb, noticeControls, noticeFade, isAnimated = false, isBlurred = false, noticeLook = "tiles", quickControls, height, testID, focusRef, onEscape, onOpen, onClear, onClearGroup, onClearAll, onToggleGroup, onDoNotDisturb, onAction } = props;
  const groups = bySource(notices);
  const isBlack = design === "column";
  const isUnderApp = isBlack && noticeLook === "under-app";
  const isMoving = isBlack && isAnimated;
  const isSettled = useIsSettled();

  const card = (n: Notice, motion: NotificationCardMotion) => (
    <NotificationCard
      key={n.id}
      notice={n}
      place={isBlack ? "column" : "center"}
      controls={noticeControls}
      fade={noticeFade}
      motion={motion}
      isBlurred={isBlurred}
      isSourceHidden={isUnderApp}
      isAnnounced={false}
      testID={`${testID}-${n.id}`}
      onOpen={() => onOpen(n.id)}
      onClose={() => onClear(n.id)}
      onAction={(action, reply) => onAction(n.id, action, reply)}
    />
  );

  const items = isBlack && !isUnderApp ? (
    <ColumnList notices={notices} openSources={openSources} motion={!isMoving ? "none" : isSettled ? "both" : "leaves"} isBlurred={isBlurred} testID={testID} card={card} onToggleGroup={onToggleGroup} />
  ) : (
    <Items role="list" aria-label={S.notifications} testID={`${testID}-list`} $spaced={isBlack}>
      {groups.map(g => {
        const name = SOURCES[g.source].name;
        const isSingle = g.notices.length === 1;
        if (isSingle && !isUnderApp) return card(g.notices[0]!, "none");
        const isOpen = openSources.includes(g.source);
        return (
          <Group key={g.source} role="group" aria-label={S.groupOf(name, g.notices.length)} testID={`${testID}-group-${g.source}`}>
            <GroupHeader role="none" $gutter={isBlack}>
              {isUnderApp ? (
                <SourceMark role="none" $source={g.source}><Icon icon={SOURCES[g.source].icon} size={12} stroke={2} /></SourceMark>
              ) : null}
              <GroupName>{name}</GroupName>
              {isSingle ? null : (
                <>
                  <Button size="small" variant="light" testID={`${testID}-group-${g.source}-toggle`} onPress={() => onToggleGroup(g.source)}>
                    {isOpen ? S.showLess : S.showAll(g.notices.length - 1)}
                  </Button>
                  <IconButton label={S.clearGroup(name)} icon={x} size="small" variant="light" isRound testID={`${testID}-group-${g.source}-clear`} onPress={() => onClearGroup(g.source)} />
                </>
              )}
            </GroupHeader>
            {(isOpen ? g.notices : g.notices.slice(0, 1)).map(n => card(n, "none"))}
          </Group>
        );
      })}
    </Items>
  );

  const list = (
    <ListSide role="none" $design={design} $moves={isMoving}>
      <Heading role="group" aria-label={S.notifications} $gutter={isBlack}>
        <HeadingText role="heading">{S.notifications}</HeadingText>
        {notices.length ? <Button size="small" variant="light" testID={`${testID}-clear-all`} onPress={onClearAll}>{S.clearAll}</Button> : null}
      </Heading>
      {notices.length === 0 ? (
        <Empty role="none" testID={`${testID}-empty`} $comes={isMoving && isSettled} $blurred={isBlurred}>
          <EmptyText>{S.empty}</EmptyText>
        </Empty>
      ) : (
        isBlack ? items : <Scroller scrollBar testID={`${testID}-scroll`}>{items}</Scroller>
      )}
      <Footer role="group" aria-label={S.settings} $gutter={isBlack}>
        {design === "controls" || design === "column" ? <Quiet>{isDoNotDisturb ? S.doNotDisturbOn : ""}</Quiet> : (
          <Switch isChecked={isDoNotDisturb} size="small" testID={`${testID}-dnd`} onChange={onDoNotDisturb}>{S.doNotDisturb}</Switch>
        )}
        {/* A regular button (the owner, 2026-12-22: "The notification settings button should be a regular size button."). */}
        <Button variant="light" testID={`${testID}-settings`}>{S.settings}</Button>
      </Footer>
    </ListSide>
  );

  const controls = isBlack && quickControls ? (
    <Controls role="none" $look="black">{quickControls}</Controls>
  ) : (
    <Controls role="group" aria-label={strings.status} $look={isBlack ? "black" : "inset"}>
      <ControlRow role="group" aria-label={S.wifi}>
        <ControlName>{S.wifi}</ControlName>
        <RowValue>{S.wifiNetwork}</RowValue>
        <Switch label={S.wifi} isInitiallyChecked size="small" testID={`${testID}-wifi`} />
      </ControlRow>
      <ControlRow role="group" aria-label={S.bluetooth}>
        <ControlName>{S.bluetooth}</ControlName>
        <Switch label={S.bluetooth} isInitiallyChecked size="small" testID={`${testID}-bluetooth`} />
      </ControlRow>
      <ControlRow role="group" aria-label={S.doNotDisturb}>
        <ControlName>{S.doNotDisturb}</ControlName>
        <Switch label={S.doNotDisturb} isChecked={isDoNotDisturb} size="small" testID={`${testID}-dnd`} onChange={onDoNotDisturb} />
      </ControlRow>
      <SliderRow role="group" aria-label={S.sound}>
        <ControlName>{S.sound}</ControlName>
        <Slider label={S.sound} defaultValue={56} min={0} max={100} size="small" testID={`${testID}-sound`} />
      </SliderRow>
      <SliderRow role="group" aria-label={S.display}>
        <ControlName>{S.display}</ControlName>
        <Slider label={S.display} defaultValue={75} min={0} max={100} size="small" testID={`${testID}-display`} />
      </SliderRow>
    </Controls>
  );

  return (
    <Panel
      ref={focusRef}
      role="dialog"
      aria-label={isBlack ? S.centerAndControls : S.center}
      appearance={isBlack ? "dark" : undefined}
      focusable={focusRef ? true : undefined}
      keys={onEscape ? ["Escape"] : undefined}
      onKeyDown={onEscape ? () => onEscape() : undefined}
      testID={testID}
      style={{ h: height }}
      $design={design}
    >
      {design === "controls" ? (
        <Stack role="none">
          {controls}
          {list}
        </Stack>
      ) : design === "column" ? (
        <ColumnScroller scrollBar testID={`${testID}-scroll`}>
          <ColumnStack role="none">
            {isControlsFirst ? controls : null}
            <ListPlace role="none">{list}</ListPlace>
            {isControlsFirst ? null : controls}
          </ColumnStack>
        </ColumnScroller>
      ) : list}
      {design === "middle" ? (
        <Calendar role="group" aria-label={S.today}>
          <DateLine role="heading">{S.today}</DateLine>
          <MonthRow role="toolbar" aria-label={S.month}>
            <MonthName>{S.month}</MonthName>
            <MonthButtons role="none">
              <IconButton label={S.previousMonth} icon={chevronLeft} size="small" variant="light" testID={`${testID}-previous`} />
              <IconButton label={S.nextMonth} icon={chevronRight} size="small" variant="light" testID={`${testID}-next`} />
            </MonthButtons>
          </MonthRow>
          <Grid role="group" aria-label={S.month}>
            {S.weekdays.map((d, i) => (
              <Day key={`w${i}`} role="none"><DayText $look="weekday">{d}</DayText></Day>
            ))}
            {DAYS.map((d, i) => (
              <Day key={`d${i}`} role="none">
                {d === undefined ? null : (
                  <DayNumber role="none" $today={d === TODAY}><DayText $look={d === TODAY ? "today" : "day"}>{String(d)}</DayText></DayNumber>
                )}
              </Day>
            ))}
          </Grid>
          <MonthName>{S.events}</MonthName>
          <Events role="none">
            {EVENTS.map(e => (
              <Event key={e.title} role="none">
                <EventMark role="none" $calendar={e.calendar} />
                <EventTime>{e.time}</EventTime>
                <EventTitle>{e.title}</EventTitle>
              </Event>
            ))}
          </Events>
        </Calendar>
      ) : null}
    </Panel>
  );
};
