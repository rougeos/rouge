// A code block of a task's text: the code as it is in the file, selectable, and a Copy button at
// its corner for the whole of it, which is what a command is wanted for.
import { tiwi } from "@rouge-kit/style";
import { check, copy as copyIcon } from "@rouge-kit/icons";
import { IconButton, Tooltip } from "@rouge-kit/components";
import type { FC } from "react";
import { t } from "@rouge-kit/intl";
import { useCopyText } from "./useCopyText.ts";

//
// Props.
//

interface CodeBlockProps {
  readonly text: string;
  readonly testID?: string;
}

//
// Style.
//

const Well = tiwi.view`
  w-full
  ps-3
  pe-9
  py-2
  rounded-md
  corner-continuous
  bg-fill-1
`;

const CodeText = tiwi.text`
  select-text
  w-full
  whitespace-normal
  font-mono
  text-code-xs
  text-primary
`;

const Corner = tiwi.view`
  absolute
  top-1
  end-1
`;

//
// Component.
//

export const CodeBlock: FC<CodeBlockProps> = props => {
  const { text, testID } = props;
  const { isCopied, copy } = useCopyText();
  const label = isCopied ? t`Copied` : t`Copy`;

  return (
    <Well testID={testID} role="none">
      <CodeText testID={testID && `${testID}-text`}>{text}</CodeText>
      <Corner role="none">
        <Tooltip label={label} testID={testID && `${testID}-copy-tip`}>
          <IconButton label={label} icon={isCopied ? check : copyIcon} size="small" isBare onPress={() => copy(text)} testID={testID && `${testID}-copy`} />
        </Tooltip>
      </Corner>
    </Well>
  );
};
