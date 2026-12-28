// A row of a Section (section.tsx): a label, with an optional line under it; at the start an
// optional picture (a colored tile, an app's icon, a person's picture: the row takes an element);
// at the end a value, a control, or nothing. A control too wide for the end stands under the
// label (`isWide`). A long label wraps; a long value keeps its width up to half the row and then
// wraps too, so that nothing is cut off.
//
// A row with `onPress` opens something ("Show All" too): it is one press target over the whole
// width of the panel, with a chevron at its end, and takes no control. Its press fill, its
// keyboard ring and the mark of a found row span that width, square between the panel's first
// and last row.
import { useContext, type FC, type ReactNode } from "react";
import { chevronRight } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Pressable } from "./pressable.tsx";
import type { ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SectionPlaceContext } from "./section-context.ts";

//
// Props.
//

export interface SectionRowProps {
  readonly label: Text;
  /** The name of a row that opens, where its label says too little by itself ("Show All Apps"
   *  for a row that says "Show All"). */
  readonly spokenLabel?: Text;
  /** A line under the label. */
  readonly detail?: Text;
  /** The detail takes three lines at most: for a stranger's text. */
  readonly isDetailClamped?: boolean;
  /** At the end, in the secondary ink. */
  readonly value?: Text;
  /** At the start: an element about 28 pt square. */
  readonly picture?: ReactNode;
  /** The detail says that something is wrong, in the danger color. */
  readonly isWarning?: boolean;
  /** The control stands under the label. */
  readonly isWide?: boolean;
  /** The setting cannot be changed now: the row fades. Its control is disabled by its own prop. */
  readonly isDisabled?: boolean;
  /** A search led here: a tint of the accent behind the row, with nothing moving. */
  readonly isMarked?: boolean;
  /** The control is given this row's label as its own name, so assistive technology is not told
   *  the label twice: `<SectionRow label={t`Wi-Fi`} isLabelOfControl><Switch label={t`Wi-Fi`} />`. */
  readonly isLabelOfControl?: boolean;
  /** Previews only, for a row with `onPress`: paint as pressed or keyboard focused. */
  readonly forceState?: readonly ForcedState[];
  readonly testID?: string;
  /** The control. None on a row with `onPress`. */
  readonly children?: ReactNode;
  readonly onPress?: () => void;
}

//
// Style.
//

const Still = tiwi(Column)`
  w-full
  corner-continuous

  ${{
    first: "rounded-t-lg",
    last: "rounded-b-lg",
    marked: "bg-accent-tint",
  }}
`;

// The ring is drawn inside the row, so that it covers no neighbour and stays on the panel.
const Opening = tiwi(Pressable)`
  flex
  flex-col
  min-w-0
  w-full
  corner-continuous
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
  ring-inset

  ${{
    first: "rounded-t-lg",
    last: "rounded-b-lg",
    marked: "bg-accent-tint",
  }}
`;

// The hairline stands 12 pt in from the panel's edges, above the row and outside its 40 pt.
const Inset = tiwi(Column)`
  mx-3

  ${{
    ruled: `
      border-t
      border-line-0
    `,
  }}
`;

const Content = tiwi(Row)`
  items-center
  gap-2.5
  min-h-10
  py-1.5
`;

const Start = tiwi(Row)`
  shrink-0

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Labels = tiwi(Column)`
  flex-1
`;

const Label = tiwi.text`
  text-xs
  text-primary
  whitespace-normal

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Detail = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal

  ${{
    warning: "text-danger",
    disabled: "opacity-disabled",
    clamped: "line-clamp-3",
  }}
`;

const Under = tiwi(Column)`
  items-start
  pt-1.5
`;

const Value = tiwi.text`
  shrink-0
  max-w-1/2
  text-xs
  text-secondary
  text-end
  tabular-nums
  whitespace-normal

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Chevron = tiwi.view`
  shrink-0
  text-secondary

  ${{
    disabled: "opacity-disabled",
  }}
`;

//
// Component.
//

// A row's content and its two lines are each a group, with no name: a row's control stands beside
// its own texts and no other row's, for assistive technology and for the picture check of labels
// and controls (test/checks.mjs, rowCentring).

export const SectionRow: FC<SectionRowProps> = props => {
  const { label, spokenLabel, detail, isDetailClamped, value, picture, isWarning, isWide, isDisabled, isMarked, isLabelOfControl, forceState, testID, children, onPress } = props;
  const place = useContext(SectionPlaceContext);
  const isFirst = place === "first" || place === "only";
  const isLast = place === "last" || place === "only";

  const content = (
    <Inset role="none" $ruled={!isFirst} testID={testID && `${testID}-line`}>
      <Content role="group" testID={testID && `${testID}-content`}>
        {picture !== undefined && <Start role="none" $disabled={isDisabled}>{picture}</Start>}
        <Labels role="group">
          <Label role={isLabelOfControl ? "none" : undefined} $disabled={isDisabled} testID={testID && `${testID}-label`}>{label}</Label>
          {detail !== undefined && <Detail $warning={isWarning} $disabled={isDisabled} $clamped={isDetailClamped} testID={testID && `${testID}-detail`}>{detail}</Detail>}
          {isWide && <Under role="none">{children}</Under>}
        </Labels>
        {value !== undefined && <Value $disabled={isDisabled} testID={testID && `${testID}-value`}>{value}</Value>}
        {!isWide && children}
        {onPress && <Chevron role="none" $disabled={isDisabled}><Icon icon={chevronRight} size={14} /></Chevron>}
      </Content>
    </Inset>
  );

  if (!onPress) {
    return <Still role="none" $first={isFirst} $last={isLast} $marked={isMarked} testID={testID}>{content}</Still>;
  }
  return (
    <Opening label={spokenLabel ?? label} description={detail !== undefined && value !== undefined ? t`${detail}, ${value}` : detail ?? value}
      isDisabled={isDisabled} forceState={forceState} $first={isFirst} $last={isLast} $marked={isMarked} testID={testID} onPress={onPress}>
      {content}
    </Opening>
  );
};
