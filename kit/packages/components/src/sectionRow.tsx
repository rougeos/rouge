// A row of a Section (section.tsx): a label, with an optional line under it; at the start an
// optional picture (a colored tile, an app's icon, a person's picture: the row takes an element);
// at the end a value, a control, or nothing. A control too wide for the end stands under the
// label (`isWide`). A long label wraps; a long value keeps its width up to half the row and then
// wraps too, so that nothing is cut off. A value
// typed in the row is its child `<TextInput variant="row" />` (the child itself, not a wrapper).
//
// A row with `onPress` opens something ("Show All" too): it is one press target over the whole
// width of the panel, with a chevron at its end, and takes no control. Its press fill, its
// keyboard ring and the mark of a found row span that width, square between the panel's first
// and last row. While it is pressed, the lines above and under it hide, as the separators beside a
// pressed table header or joined button do (owner, 2026-12-28, T372: "When section rows are
// pressed, we should hide separators, like we do in other similar controls."). One that does
// something at once, and opens nothing, has no chevron (`isAction`).
//
// What is no row (a chart, a bar, a picture) is a SectionPart (sectionPart.tsx).
import { isValidElement, useContext, type FC, type ReactNode } from "react";
import { chevronRight } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Pressable } from "./pressable.tsx";
import type { ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SectionPlaceContext } from "./section-context.ts";
import { SectionRowLookContext } from "./section-row-look.ts";
import { SectionLine } from "./sectionLine.tsx";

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
  /** The value is a number that stands over or under other rows' numbers: its digits line up with
   *  theirs. Leave it out for a number alone among words (owner, 2026-12-28, T372). */
  readonly isAlignedNumber?: boolean;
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
  /** For a row with `onPress`: it does something at once and opens nothing (joins a network,
   *  checks again), so it has no chevron. */
  readonly isAction?: boolean;
  /** The line under the label says how something stands, and a screen reader is told when it
   *  changes or comes, once; a row with no such line and no control says it with its label. What
   *  runs beside it (a percentage, the time left) goes in `value`, which is not told. Not for a row
   *  with `onPress`. */
  readonly isStatus?: boolean;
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
    place: {
      first: "rounded-t-lg",
      middle: "",
      last: "rounded-b-lg",
      only: "rounded-lg",
    },
    marked: "bg-accent-tint",
  }}
`;

// The ring is drawn inside the row, so that it covers no neighbour and stays on the panel.
const Opening = tiwi(Pressable)`
  group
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
    place: {
      first: "rounded-t-lg",
      middle: "",
      last: "rounded-b-lg",
      only: "rounded-lg",
    },
    marked: "bg-accent-tint",
  }}
`;

const Inset = tiwi(Column)`
  px-3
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

  ${{
    // Beside a field, which takes the rest of the row, the label keeps its own width.
    field: `
      flex-auto
      grow-0
    `,
    // T2823's candidates, for a row with a line under its label.
    lines: {
      today: "",
      smaller: `
        gap-0.5
        py-0.5
      `,
      weight: `
        gap-0.5
        py-0.5
      `,
      air: `
        gap-0.5
        py-1
      `,
    },
  }}
`;

const Label = tiwi.text`
  text-xs
  text-primary
  whitespace-normal

  ${{
    medium: "font-medium",
    larger: "text-base",
    disabled: "opacity-disabled",
  }}
`;

const Detail = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal

  ${{
    lines: {
      today: "",
      smaller: `
        text-[11px]
        leading-[14px]
      `,
      weight: "leading-[15px]",
      air: "leading-[15px]",
    },
    larger: {
      none: "",
      today: `
        text-[15px]
        leading-[20px]
      `,
      smaller: `
        text-[14px]
        leading-[17px]
      `,
      weight: `
        text-[15px]
        leading-[19px]
      `,
      air: `
        text-[15px]
        leading-[19px]
      `,
    },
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
  whitespace-normal

  ${{
    aligned: "tabular-nums",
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
  const { label, spokenLabel, detail, isDetailClamped, value, isAlignedNumber, picture, isWarning, isWide, isDisabled, isMarked, isLabelOfControl, isAction, isStatus, forceState, testID, children, onPress } = props;
  const place = useContext(SectionPlaceContext);
  const { lines, isLargerText } = useContext(SectionRowLookContext);
  // Read off the child itself, so that the row is right in its first frame.
  const hasField = !isWide && isValidElement<{ readonly variant?: unknown }>(children) && children.props.variant === "row";

  const content = (
    <Inset role="none">
      <Content role="group" testID={testID && `${testID}-content`}>
        {picture !== undefined && <Start role="none" $disabled={isDisabled}>{picture}</Start>}
        <Labels $field={hasField} $lines={detail === undefined ? "today" : lines} role="group">
          <Label role={isLabelOfControl ? "none" : isStatus && detail === undefined ? "status" : undefined} $disabled={isDisabled} $larger={isLargerText} $medium={lines === "weight" && detail !== undefined} testID={testID && `${testID}-label`}>{label}</Label>
          {detail !== undefined && <Detail role={isStatus ? "status" : undefined} $warning={isWarning} $disabled={isDisabled} $clamped={isDetailClamped} $lines={lines} $larger={isLargerText ? lines : "none"} testID={testID && `${testID}-detail`}>{detail}</Detail>}
          {isWide && <Under role="none">{children}</Under>}
        </Labels>
        {value !== undefined && <Value $aligned={isAlignedNumber} $disabled={isDisabled} testID={testID && `${testID}-value`}>{value}</Value>}
        {!isWide && children}
        {onPress && !isAction && <Chevron role="none" $disabled={isDisabled}><Icon icon={chevronRight} size={14} /></Chevron>}
      </Content>
    </Inset>
  );

  return (
    <>
      <SectionLine isMarked={isMarked ?? false} testID={testID && `${testID}-line`} />
      {onPress ? (
        <Opening label={spokenLabel ?? label} description={detail !== undefined && value !== undefined ? t`${detail}, ${value}` : detail ?? value}
          isDisabled={isDisabled} forceState={forceState} $place={place} $marked={isMarked} testID={testID} onPress={onPress}>
          {content}
        </Opening>
      ) : (
        <Still role="none" $place={place} $marked={isMarked} testID={testID}>{content}</Still>
      )}
    </>
  );
};
