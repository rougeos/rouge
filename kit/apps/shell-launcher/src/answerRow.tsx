// The row of the answer to a sum or a conversion: what was typed, and at its end the answer. Return or
// a press copies the answer, and the row then says so.
import type { FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { calculator, check, ruler } from "@rouge-kit/icons";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { ResultRow } from "./resultRow.tsx";
import type { Answer } from "./sums.ts";

//
// Props.
//

interface AnswerRowProps {
  readonly answer: Answer;
  readonly isSelected: boolean;
  readonly isCopied: boolean;
  readonly testID: string;
  readonly onCopy: (answer: Answer) => void;
}

//
// Style.
//

// As large as an app's icon, so that the texts of the rows are in one column.
const Mark = tiwi(Row)`
  items-center
  justify-center
  shrink-0
  size-[22px]
`;

const Asked = tiwi.text`
  grow
  w-0
  text-sm
  truncate
`;

const Copied = tiwi.text`
  shrink-0
  text-sm
  text-secondary-material

  ${{
    selected: "text-accent-ink",
  }}
`;

const Shown = tiwi.text`
  shrink-0
  text-sm
  font-semibold
`;

//
// Component.
//

export const AnswerRow: FC<AnswerRowProps> = props => {
  const { answer, isSelected, isCopied, testID, onCopy } = props;
  const { kind, asked, shown } = answer;

  return (
    <ResultRow label={t`${asked} equals ${shown}`} size="regular" isSelected={isSelected} testID={`${testID}-answer`} onPress={() => onCopy(answer)}>
      <Mark role="none">
        <Icon icon={isCopied ? check : kind === "sum" ? calculator : ruler} size={18} />
      </Mark>
      <Asked role="none">{asked}</Asked>
      {isCopied ? <Copied role="status" testID={`${testID}-copied`} $selected={isSelected}><Tr>Copied</Tr></Copied> : null}
      <Shown role="none" testID={`${testID}-answer-shown`}>{shown}</Shown>
    </ResultRow>
  );
};
