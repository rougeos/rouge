// What there is to warn of: a triangle in the warning color and the sentence in the text's own (D250).
import type { FC, ReactNode } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { triangleAlert } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface RiskWarningProps {
  /** Inset from the edges of the card it stands in. */
  readonly isInset: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-1.5
  shrink-0

  ${{
    inset: "mx-5",
  }}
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

export const RiskWarning: FC<RiskWarningProps> = props => {
  const { isInset, children } = props;

  return (
    <Layout role="none" $inset={isInset} testID="question-warning">
      <Mark role="none"><Icon icon={triangleAlert} size={14} /></Mark>
      <Words>{children}</Words>
    </Layout>
  );
};
