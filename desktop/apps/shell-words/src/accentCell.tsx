// One accent of the bar: the letter, large enough to tell é from è, and its number under it (or beside it).
import type { FC } from "react";
import { Pressable } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface AccentCellProps {
  readonly accent: string;
  readonly name: Text;
  /** Its key. Empty for one that has none. */
  readonly digit: string;
  readonly isMarked: boolean;
  readonly isNumberBeside?: boolean;
  readonly isContrastHigh?: boolean;
  readonly testID: string;
  readonly onMark: () => void;
  readonly onPick: () => void;
}

//
// Style.
//

const Over = tiwi.view`
  flex
  shrink-0
`;

const Cell = tiwi(Pressable)`
  flex
  items-center
  justify-center
  rounded-lg
  corner-continuous
  text-primary

  ${{
    lay: {
      under: "flex-col w-8 h-12",
      beside: "flex-row h-9 px-2 gap-1.5",
    },
    marked: "bg-accent text-on-accent",
  }}
`;

const Letter = tiwi.text`
  text-[22px]
  leading-[28px]
`;

const Digit = tiwi.text`
  text-[11px]
  leading-[13px]
  text-secondary-material

  ${{
    marked: "text-on-accent",
    contrasted: "text-primary",
  }}
`;

//
// Component.
//

export const AccentCell: FC<AccentCellProps> = props => {
  const { accent, name, digit, isMarked, isNumberBeside, isContrastHigh, testID, onMark, onPick } = props;
  const number = (
    <Digit $marked={isMarked} $contrasted={isContrastHigh && !isMarked} style={isNumberBeside ? undefined : { h: 13 }}>{digit}</Digit>
  );

  return (
    <Over role="none" onHoverIn={onMark}>
      <Cell $lay={isNumberBeside ? "beside" : "under"} $marked={isMarked} role="button" label={name} isSelected={isMarked} isFocusable={false} testID={testID} onPress={onPick}>
        {isNumberBeside ? number : null}
        <Letter>{accent}</Letter>
        {isNumberBeside ? null : number}
      </Cell>
    </Over>
  );
};
