// A setting's row for the spacing comparison (T454): a copy of the settings prototype's row
// (T372, formRow.tsx, its `panels` look), the label at the start with its description under it,
// the control at the end, a hairline above every row but the first, at least 40 pt tall. Its
// spacing comes from the set in use (spacing-sets.ts).
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { useSpacing } from "./spacing-sets.ts";

//
// Props.
//

interface SpacingFormRowProps {
  readonly label: Text;
  readonly description: Text | undefined;
  readonly isFirst: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  w-full
  min-h-10

  ${{
    rule: `
      border-t
      border-line-0
    `,
  }}
`;

const Texts = tiwi(Column)`
  grow
  shrink
`;

const Label = tiwi.text`
  text-xs
  text-primary
  whitespace-normal
`;

const Description = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Control = tiwi(Row)`
  items-center
  shrink-0
`;

//
// Component.
//

export const SpacingFormRow: FC<SpacingFormRowProps> = props => {
  const { label, description, isFirst, children } = props;
  const s = useSpacing();
  return (
    <Layout $rule={!isFirst} style={{ pt: s.boxY, pb: s.boxY, gap: s.labelToValue }}>
      <Texts style={{ gap: s.labelToDescription }}>
        <Label>{label}</Label>
        {description !== undefined ? <Description>{description}</Description> : undefined}
      </Texts>
      <Control>{children}</Control>
    </Layout>
  );
};
