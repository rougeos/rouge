// What a tab says, its icon and name, and whether the close button would be over them (T2814; the
// owner, 2026-12-31: the icon gave way "even when there's enough space next to the button"). The
// words are centered, so where they start follows from the laid-out widths of the tab and of them.
// Where they would start before the button's room, the icon is unseen under the button, and words
// with no icon move past it. With `iconCenter` the icon is not with the words: it stands where the
// button comes, and gives its place to it. It is the tab's own, and part of `Tabs`.
import { useRef, type FC } from "react";
import type { Icon as IconData } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "./icon.tsx";

//
// Constants.
//

const ICON_SIDE = 14;

//
// Props.
//

export interface TabLabelProps {
  readonly title: Text;
  readonly icon: IconData | undefined;
  readonly ink: "primary" | "secondary" | "material";
  /** The close button shows: the pointer is on the tab, and it can be closed. */
  readonly isButtonShown: boolean;
  /** A new tab's words wait for its room. */
  readonly isEntering: boolean;
  /** What the pointer changes fades. */
  readonly isFading: boolean;
  /** How far from the tab's start the words have to begin to be clear of the button. */
  readonly closeRoom: number;
  /** What the tab keeps at each side of its words. */
  readonly padding: number;
  /** An icon at the tab's start: how far from the start its middle is, the close button's. */
  readonly iconCenter: number | undefined;
  /** The tab's own: the icon's and the words' follow from it. */
  readonly testID: string | undefined;
}

//
// Style.
//

// The tab's width inside its shape, its padding too.
const Span = tiwi.view`
  absolute
  inset-0
`;

// Where an icon at the tab's start stands, apart from the words.
const Leading = tiwi.view`
  absolute
  top-0
  bottom-0
  start-0
  flex
  flex-row
  items-center

  ${{
    entering: `
      enter-fade
      enter-delay-200
    `,
  }}
`;

// The tab is 9 tenths grown after 200 ms.
const Label = tiwi.view`
  flex
  flex-row
  min-w-0
  shrink
  items-center
  justify-center
  gap-1.5

  ${{
    entering: `
      enter-fade
      enter-delay-200
    `,
  }}
`;

// The words and the icon say their own color: one that is only inherited lands at once, with no fade.
// The tab's icon is unseen where the close button is over it.
const Mark = tiwi(Icon)`
  shrink-0

  ${{
    ink: {
      primary: `text-primary`,
      secondary: `
        text-secondary
        inactive:text-secondary
      `,
      material: `text-secondary-material`,
    },
    covered: `opacity-0`,
    fading: `motion-state`,
  }}
`;

const Title = tiwi.text`
  min-w-0
  shrink
  text-xs
  truncate

  ${{
    ink: {
      primary: `text-primary`,
      secondary: `
        text-secondary
        inactive:text-secondary
      `,
      material: `text-secondary-material`,
    },
    fading: `motion-state`,
  }}
`;

//
// Component.
//

export const TabLabel: FC<TabLabelProps> = props => {
  const { title, icon, ink, isButtonShown, isEntering, isFading, closeRoom, padding, iconCenter, testID } = props;
  const span = useRef<HostNode>(null);
  const label = useRef<HostNode>(null);
  const width = useViewSize(span)?.width;
  const words = useViewSize(label)?.width;
  // Half a point for the layout's rounding: words cut in a wide tab start right at the room.
  // An icon at the start is where the button comes: it always gives way.
  const isAtStart = iconCenter !== undefined && !!icon;
  const isCovered = isButtonShown && (isAtStart || width !== undefined && words !== undefined
    && Math.max(padding, (width - words) / 2) < closeRoom - 0.5);
  const mark = icon
    ? <Mark icon={icon} size={ICON_SIDE} $ink={ink} $covered={isCovered} $fading={isFading} testID={testID && `${testID}-icon`} />
    : undefined;
  return (
    <>
      <Span role="none" ref={span} aria-hidden />
      {isAtStart ? (
        <Leading role="none" $entering={isEntering} style={{ ml: iconCenter - ICON_SIDE / 2 }}>{mark}</Leading>
      ) : undefined}
      <Label role="none" ref={label} $entering={isEntering} style={{ ml: isCovered && !icon ? closeRoom - padding : 0 }}>
        {isAtStart ? undefined : mark}
        <Title $ink={ink} $fading={isFading} testID={testID && `${testID}-title`}>{title}</Title>
      </Label>
    </>
  );
};
