// The list: a menu's surface with a page of words, each with the number that is its key. Under them,
// where there are more, a mark for each way that the list goes on.
import type { FC } from "react";
import { Column, Icon, Row } from "@rouge-kit/components";
import { chevronDown, chevronUp } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { WordRow } from "./wordRow.tsx";

//
// Props.
//

interface WordListProps {
  readonly rows: readonly string[];
  /** The place of the one that Space takes. */
  readonly marked: number | undefined;
  /** What is typed so far, for an app that may not show it. */
  readonly text: string | undefined;
  readonly hasBefore: boolean;
  readonly hasAfter: boolean;
  readonly testID: string;
  readonly onPick: (index: number) => void;
}

//
// Style.
//

const Plate = tiwi(Column)`
  py-1
  min-w-20
  rounded-xl
  corner-continuous
  bg-chrome
  translucent:bg-material
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const Typed = tiwi.text`
  max-w-[480px]
  truncate-fade
  mx-1
  px-2
  py-1
  text-xs
  text-secondary-material
`;

const Pages = tiwi(Row)`
  mx-1
  px-2
  h-5
  items-center
  gap-related
  text-secondary-material
`;

const Way = tiwi.view`
  ${{
    none: "opacity-disabled",
  }}
`;

//
// Component.
//

export const WordList: FC<WordListProps> = props => {
  const { rows, marked, text, hasBefore, hasAfter, testID, onPick } = props;

  return (
    <Plate isWindowMaterial takesPointer role="listbox" aria-label={t`Words`} testID={testID}>
      {text === undefined ? null : <Typed testID={`${testID}-typed`}>{text}</Typed>}
      {rows.map((word, index) => (
        <WordRow key={index} word={word} number={index + 1} isMarked={index === marked} testID={`${testID}-${index + 1}`} onPick={() => onPick(index)} />
      ))}
      {hasBefore || hasAfter ? (
        <Pages role="none">
          <Way role="none" $none={!hasBefore}><Icon icon={chevronUp} size={12} /></Way>
          <Way role="none" $none={!hasAfter}><Icon icon={chevronDown} size={12} /></Way>
        </Pages>
      ) : null}
    </Plate>
  );
};
