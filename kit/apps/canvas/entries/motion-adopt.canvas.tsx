// Where the standard motion would change what is on screen today (T291, D229; kit/docs/motion.md,
// "Where motion is today"): each entry plays today's motion beside the standard's, on the same
// press. The notification center's is a switch in its own entry ("Desktop: notifications and
// controls on black (compare)", Motion: "The standard motion"); these are the next three, the
// places where the difference is largest among those the owner has not settled:
//
// - "appearing and leaving": every element with an entrance or an exit and no spring of its own
//   plays the core's default curves (150 ms ease-out in, 120 ms ease-in out; theme.rs ENTER_CURVE,
//   EXIT_CURVE), the bar's now-playing item among them; the standard is Appear.
// - "a drag's return": the `drag` prop's default return (0.5 s, bounce 0.35, about 7% past);
//   the standard is Follow.
// - "changes of size": spring-settle (0.35 s, bounce 0.15), which CrossFade's box, the animated
//   number's places and the bar item's width move on; the standard is Resize.
//
// Knobs (for agents and checks; the buttons set the same ones): shown (the popovers), large (the
// sizes).
import { useEffect, useState, type FC, type ReactNode } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row } from "@rouge-kit/components";

//
// Constants.
//

const GROUP = "Foundations/Motion";
/** How long a closing popover stays mounted with its way-away spring before it leaves, so that
 *  its exit plays on that spring (the core takes one spring per element: kit/docs/motion.md, "What
 *  the framework cannot do yet"). The same wait on both sides. */
const LEAVE_AFTER_MS = 34;
const TITLES = { short: "Now playing", long: "A much longer title, still playing" };

//
// Props.
//

interface SideProps {
  readonly title: string;
  readonly note: string;
  readonly children: ReactNode;
}

interface PopoverSideProps {
  readonly isStandard: boolean;
  readonly isShown: boolean;
}

interface SizeSideProps {
  readonly isStandard: boolean;
  readonly isLarge: boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Controls = tiwi(Row)`
  items-center
  gap-3
`;

const Note = tiwi.text`
  w-[680px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Sides = tiwi(Row)`
  gap-6
`;

const SideBox = tiwi(Column)`
  gap-2
  w-[320px]
`;

const SideTitle = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const SideNote = tiwi.text`
  w-[320px]
  h-8
  text-xs
  text-tertiary
  whitespace-normal
`;

const Stage = tiwi.view`
  relative
  overflow-hidden
  w-[320px]
  h-[200px]
  rounded-lg
  bg-fill-1
`;

const Trigger = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  h-7
  w-24
  rounded-lg
  bg-fill-3
`;

const Label = tiwi.text`
  text-xs
  text-primary
`;

const Popover = tiwi.view`
  absolute
  w-[200px]
  h-[110px]
  rounded-xl
  bg-surface-1
  shadow-floating
  enter-scale

  ${{
    motion: {
      today: "exit-fade",
      in: "motion-appear exit-scale",
      out: "motion-appear-out exit-scale",
    },
  }}
`;

const PopupLine = tiwi.view`
  h-2
  mx-3
  mt-3
  rounded-full
  bg-fill-3
`;

const Dragged = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  w-[120px]
  h-[80px]
  rounded-xl
  bg-accent-tint
`;

const SizeStack = tiwi(Column)`
  absolute
  items-start
  gap-4
`;

const Pill = tiwi(Row)`
  items-center
  h-7
  px-3
  rounded-full
  bg-fill-3

  ${{
    motion: {
      today: "spring-settle",
      standard: "motion-resize",
    },
  }}
`;

const Card = tiwi.view`
  rounded-xl
  bg-accent-tint

  ${{
    motion: {
      today: "spring-settle",
      standard: "motion-resize",
    },
  }}
`;

//
// Component.
//

const Side: FC<SideProps> = props => {
  const { title, note, children } = props;
  return (
    <SideBox>
      <SideTitle>{title}</SideTitle>
      <SideNote>{note}</SideNote>
      <Stage>{children}</Stage>
    </SideBox>
  );
};

/** A popover that opens from its trigger and closes; on the standard, its way away is the shorter
 *  spring, set for one commit before it leaves. */
const PopoverSide: FC<PopoverSideProps> = props => {
  const { isStandard, isShown } = props;
  const [isMounted, setIsMounted] = useState(isShown);
  useEffect(() => {
    if (isShown) {
      setIsMounted(true);
      return;
    }
    const t = setTimeout(() => setIsMounted(false), LEAVE_AFTER_MS);
    return () => clearTimeout(t);
  }, [isShown]);
  const lines = [<PopupLine key="a" style={{ w: 140 }} />, <PopupLine key="b" style={{ w: 100 }} />, <PopupLine key="c" style={{ w: 160 }} />];
  return (
    <>
      <Trigger style={{ abs: [20, 16] }}><Label>Options</Label></Trigger>
      {isMounted ? (
        <Popover testID={isStandard ? "ma-popover-standard" : "ma-popover-today"} $motion={isStandard ? (isShown ? "in" : "out") : "today"} style={{ abs: [20, 50], transformOrigin: "top left" }}>{lines}</Popover>
      ) : undefined}
    </>
  );
};

const SizeSide: FC<SizeSideProps> = props => {
  const { isStandard, isLarge } = props;
  const id = isStandard ? "standard" : "today";
  return (
    <SizeStack style={{ abs: [16, 16] }}>
      <Pill testID={`ma-pill-${id}`} $motion={id}><Label>{isLarge ? TITLES.long : TITLES.short}</Label></Pill>
      <Card testID={`ma-card-${id}`} $motion={id} style={isLarge ? { w: 280, h: 112 } : { w: 120, h: 56 }} />
    </SizeStack>
  );
};

//
// Entries.
//

export const Appearing = entry("Motion: appearing and leaving, today and the standard (compare)", () => {
  const k = useKnobs({ shown: knob<boolean>(true, [true, false]) });
  return (
    <Page testID="ma-appear">
      <Controls>
        <Button size="small" testID="ma-appear-open" onPress={() => setKnobs({ shown: true })}>Open</Button>
        <Button size="small" testID="ma-appear-close" onPress={() => setKnobs({ shown: false })}>Close</Button>
      </Controls>
      <Note>Every element that fades or scales in and out with no spring of its own (the bar's now-playing item, for one) plays the core's default curves today. The standard gives it Appear.</Note>
      <Sides>
        <Side title="Today" note="150 ms ease-out in, from 96% of its size; 120 ms ease-in out, a fade alone (the core's default curves)."><PopoverSide isStandard={false} isShown={k.shown} /></Side>
        <Side title="The standard: Appear" note="A spring with no bounce: 0.25 s in, from 96%; 0.2 s out, back to 96% (motion-appear, motion-appear-out)."><PopoverSide isStandard isShown={k.shown} /></Side>
      </Sides>
    </Page>
  );
}, { group: GROUP, size: [720, 420], padding: 20, center: false });

export const DragReturn = entry("Motion: a drag's return, today and the standard (compare)", () => (
  <Page testID="ma-drag">
    <Note>Drag each card sideways and let go: it returns from the speed it had. Today a drag that names no spring returns on the core's default.</Note>
    <Sides>
      <Side title="Today" note="0.5 s, bounce 0.35: it passes its rest by about 7% and comes back (the drag prop's default).">
        <Dragged testID="ma-drag-today" drag={{ axis: "x" }} style={{ abs: [100, 60] }}><Label>Drag me</Label></Dragged>
      </Side>
      <Side title="The standard: Follow" note="A spring with no bounce, 0.3 s, from the release's speed (motion-follow).">
        <Dragged testID="ma-drag-standard" drag={{ axis: "x", spring: [0.3, 0] }} style={{ abs: [100, 60] }}><Label>Drag me</Label></Dragged>
      </Side>
    </Sides>
  </Page>
), { group: GROUP, size: [720, 380], padding: 20, center: false });

export const Sizes = entry("Motion: changes of size, today and the standard (compare)", () => {
  const k = useKnobs({ large: knob<boolean>(false, [true, false]) });
  return (
    <Page testID="ma-size">
      <Controls>
        <Button size="small" testID="ma-size-grow" onPress={() => setKnobs({ large: true })}>Grow</Button>
        <Button size="small" testID="ma-size-shrink" onPress={() => setKnobs({ large: false })}>Shrink</Button>
      </Controls>
      <Note>A box that takes its content's new size: CrossFade's box, the animated number's places and the bar item's title move on spring-settle today. The standard gives them Resize.</Note>
      <Sides>
        <Side title="Today" note="spring-settle: 0.35 s, bounce 0.15 (passes its size by under 1%)."><SizeSide isStandard={false} isLarge={k.large} /></Side>
        <Side title="The standard: Resize" note="A spring with no bounce, 0.3 s (motion-resize)."><SizeSide isStandard isLarge={k.large} /></Side>
      </Sides>
    </Page>
  );
}, { group: GROUP, size: [720, 420], padding: 20, center: false });
