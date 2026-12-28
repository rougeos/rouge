// One word of the list, as a menu's row is: its number, and the word. The marked one is filled.
import type { FC } from "react";
import { Pressable, useMetrics } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface WordRowProps {
  readonly word: string;
  readonly number: number;
  readonly isMarked: boolean;
  readonly testID: string;
  readonly onPick: () => void;
}

//
// Style.
//

const Line = tiwi(Pressable)`
  flex
  flex-row
  items-center
  mx-1
  gap-controls
  corner-continuous
  active:bg-fill-3

  ${{
    marked: "bg-fill-2",
  }}
`;

const Digit = tiwi.text`
  shrink-0
  w-2
  text-secondary-material
`;

const Word = tiwi.text`
  shrink-0
  text-primary
`;

//
// Component.
//

export const WordRow: FC<WordRowProps> = props => {
  const { word, number, isMarked, testID, onPick } = props;
  const m = useMetrics();

  return (
    <Line $marked={isMarked} label={word} isSelected={isMarked} isFocusable={false} style={{ h: m.height, radius: m.radius, pl: m.pad, pr: m.pad, size: m.text, lh: m.line }} testID={testID} onPress={onPick}>
      <Digit>{number}</Digit>
      <Word>{word}</Word>
    </Line>
  );
};
