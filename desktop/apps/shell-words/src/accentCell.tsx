// One accent of the bar: the letter, at the size of the text beside it, and its number small under it (or
// beside it). As small as é can still be told from è, and large enough to press.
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

// Its corner is the bar's, less the padding between them.
const Cell = tiwi(Pressable)`
  flex
  items-center
  justify-center
  rounded-md
  corner-continuous
  text-primary

  ${{
    lay: {
      under: "flex-col w-5 h-7.5 pt-px",
      beside: "flex-row h-7.5 min-w-5 px-1 gap-1",
    },
    marked: "bg-accent text-accent-ink",
  }}
`;

const Letter = tiwi.text`
  shrink-0
  text-xs
`;

const Digit = tiwi.text`
  shrink-0
  text-[11px]
  leading-[14px]
  text-secondary-material

  ${{
    marked: "text-accent-ink",
    contrasted: "text-primary",
  }}
`;

//
// Component.
//

export const AccentCell: FC<AccentCellProps> = props => {
  const { accent, name, digit, isMarked, isNumberBeside, isContrastHigh, testID, onMark, onPick } = props;
  // One with no key keeps the number's room under it, so that the letters stay level; beside, there is none.
  const number = isNumberBeside && !digit ? null : (
    <Digit $marked={isMarked} $contrasted={isContrastHigh && !isMarked} style={isNumberBeside ? undefined : { h: 14 }}>{digit}</Digit>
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
