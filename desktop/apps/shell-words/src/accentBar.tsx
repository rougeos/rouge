// The accents of a held letter (T2699): a small menu with the material of the list of words (wordList.tsx),
// laid as one row beside the caret. It is low, so it keeps half the list's padding and a smaller corner. Each has the number that is its key; past the tenth there is none, and the arrows and the
// pointer reach them.
import type { FC } from "react";
import { Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AccentCell } from "./accentCell.tsx";

//
// Props.
//

export interface AccentBarProps {
  /** The letter that is held. */
  readonly letter: string;
  readonly accents: readonly string[];
  /** The place of the one that Return takes. None as the bar opens. */
  readonly marked: number | undefined;
  readonly areNumbersBeside?: boolean;
  readonly isContrastHigh?: boolean;
  readonly testID: string;
  readonly onMark: (index: number) => void;
  readonly onPick: (index: number) => void;
}

//
// Style.
//

const Plate = tiwi(Row)`
  p-0.5
  gap-0.5
  rounded-lg
  corner-continuous
  bg-chrome
  translucent:bg-material
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu

  ${{
    contrasted: `
      bg-surface-1
      dark:bg-surface-2
      translucent:bg-surface-1
      border
      border-line-3
      dark:border-line-3
    `,
  }}
`;

//
// Component.
//

export const AccentBar: FC<AccentBarProps> = props => {
  const { letter, accents, marked, areNumbersBeside, isContrastHigh, testID, onMark, onPick } = props;
  const count = accents.length;

  return (
    <Plate isWindowMaterial takesPointer $contrasted={isContrastHigh} role="listbox" aria-label={t`Accents of ${letter}`} testID={testID}>
      {accents.map((accent, index) => {
        const place = index + 1;
        return (
          <AccentCell key={accent} accent={accent} name={t`${accent}, ${place} of ${count}`} digit={place < 10 ? `${place}` : place === 10 ? "0" : ""}
            isMarked={index === marked} isNumberBeside={areNumbersBeside} isContrastHigh={isContrastHigh}
            testID={`${testID}-${place}`} onMark={() => onMark(index)} onPick={() => onPick(index)} />
        );
      })}
    </Plate>
  );
};
