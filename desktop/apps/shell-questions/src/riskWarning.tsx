// What there is to warn of: for each, a triangle in the warning color and the sentence in the text's
// own (D250).
import type { FC } from "react";
import { Column, Icon, Row } from "@rouge-kit/components";
import { triangleAlert } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { riskLines } from "./riskLines.ts";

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
  const lines = riskLines(risks, isAlone);

  return lines.length ? (
    <Layout role="none" $inset={isInset}>
      {lines.map(({ kind, text }) => (
        <Line key={kind} role="none">
          <Mark role="none"><Icon icon={triangleAlert} size={14} /></Mark>
          <Words testID={`question-warning-${kind}`}>{text}</Words>
        </Line>
      ))}
    </Layout>
  ) : null;
};
