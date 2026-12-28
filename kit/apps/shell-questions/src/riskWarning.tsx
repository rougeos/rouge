// What there is to warn of: for each, a triangle in the warning color and the sentence in the text's
// own (D250). A word that is not known is warned of in general.
import type { FC } from "react";
import { Column, Icon, Row } from "@rouge-kit/components";
import { triangleAlert } from "@rouge-kit/icons";
import { Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface RiskWarningProps {
  readonly risks: readonly string[];
  /** One thing asked alone, and not the start of an app. */
  readonly isAlone: boolean;
  /** Inset from the edges of the card it stands in. */
  readonly isInset: boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1
  shrink-0

  ${{
    inset: "mx-5",
  }}
`;

const Line = tiwi(Row)`
  items-start
  gap-1.5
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
  const { risks, isAlone, isInset } = props;
  const isMakerUnsure = risks.includes("maker-not-confirmed");
  const isSourceUnsure = risks.includes("unknown-source");
  const hasOther = risks.some((risk) => risk !== "maker-not-confirmed" && risk !== "unknown-source");

  return risks.length ? (
    <Layout role="none" $inset={isInset}>
      {isMakerUnsure ? (
        <Line role="none">
          <Mark role="none"><Icon icon={triangleAlert} size={14} /></Mark>
          <Words testID="question-warning-maker"><Tr>The publisher of this app isn’t confirmed.</Tr></Words>
        </Line>
      ) : undefined}
      {isSourceUnsure ? (
        <Line role="none">
          <Mark role="none"><Icon icon={triangleAlert} size={14} /></Mark>
          <Words testID="question-warning-source"><Tr>Where this app comes from isn’t known.</Tr></Words>
        </Line>
      ) : undefined}
      {hasOther ? (
        <Line role="none">
          <Mark role="none"><Icon icon={triangleAlert} size={14} /></Mark>
          <Words testID="question-warning-other">{isAlone ? <Tr>Allow this only if you trust the app.</Tr> : <Tr>Open this app only if you trust it.</Tr>}</Words>
        </Line>
      ) : undefined}
    </Layout>
  ) : null;
};
