// A group of settings for the spacing comparison (T454): a copy of the settings prototype's group
// (T372, formGroup.tsx), its title above, its rows on a rounded panel, a footnote under it. Its
// spacing comes from the set in use (spacing-sets.ts).
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Column } from "@rouge-kit/components";
import { useSpacing } from "./spacing-sets.ts";

//
// Props.
//

interface SpacingFormGroupProps {
  readonly title: Text;
  readonly footnote: Text | undefined;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Panel = tiwi(Column)`
  w-full
  rounded-lg
  corner-continuous
  bg-fill-1
`;

const Footnote = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const SpacingFormGroup: FC<SpacingFormGroupProps> = props => {
  const { title, footnote, children } = props;
  const s = useSpacing();
  const outside = { pl: s.relatedGap, pr: s.relatedGap };
  return (
    <Layout style={{ gap: s.titleToRows }}>
      <Title style={outside}>{title}</Title>
      <Panel style={{ pl: s.boxX, pr: s.boxX }}>{children}</Panel>
      {footnote !== undefined ? <Footnote style={outside}>{footnote}</Footnote> : undefined}
    </Layout>
  );
};
