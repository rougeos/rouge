// The one warning: a triangle in the warning color and the sentence in the text's own color (D250:
// no words in a color that could be taken for the accent).
import type { FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { triangleAlert } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface WarningProps {
  readonly words: string;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-1.5
  shrink-0
  mx-5
`;

// As tall as the sentence's first line, so that the triangle is centred on it.
const Mark = tiwi.view`
  flex
  items-center
  shrink-0
  h-4
  text-warning
`;

const Words = tiwi.text`
  flex-1
  text-xs
  font-medium
  text-primary
  whitespace-normal
`;

//
// Component.
//

export const Warning: FC<WarningProps> = props => {
  const { words, testID } = props;

  return (
    <Layout role="none" testID={testID}>
      <Mark role="none"><Icon icon={triangleAlert} size={14} /></Mark>
      <Words>{words}</Words>
    </Layout>
  );
};
