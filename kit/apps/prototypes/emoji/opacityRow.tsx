// One line of the emoji opacity comparison (T131), a dev-only trial on its branch, not to land as
// it is: what the line shows, and the same text with emoji in one of the interface's text colors.
// The solid colors are the translucent ones' opaque twins: with them, emoji are drawn opaque.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";

//
// Props.
//

interface OpacityRowProps {
  readonly tone: "primary" | "primarySolid" | "secondary" | "secondarySolid";
  readonly title: ReactNode;
  readonly detail: ReactNode;
  /** The text with emoji, drawn at 13, 16 and 28 pt. */
  readonly children: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-6
`;

const Words = tiwi(Column)`
  w-[230px]
  gap-0.5
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Detail = tiwi.text`
  text-xs
  text-secondary
`;

const Lines = tiwi(Column)`
  gap-1.5
`;

const Line = tiwi.text`
  ${{
    tone: {
      primary: "text-primary",
      primarySolid: "text-primary-solid",
      secondary: "text-secondary",
      secondarySolid: "text-secondary-solid",
    },
    size: {
      pt13: "text-[13px]",
      pt16: "text-[16px]",
      pt28: "text-[28px]",
    },
  }}
`;

//
// Component.
//

export const OpacityRow: FC<OpacityRowProps> = props => {
  const { tone, title, detail, children } = props;

  return (
    <Layout>
      <Words>
        <Title>{title}</Title>
        <Detail>{detail}</Detail>
      </Words>
      <Lines>
        <Line $tone={tone} $size="pt13">{children}</Line>
        <Line $tone={tone} $size="pt16">{children}</Line>
        <Line $tone={tone} $size="pt28">{children}</Line>
      </Lines>
    </Layout>
  );
};
