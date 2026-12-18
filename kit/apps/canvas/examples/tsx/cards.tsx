// example:start
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-4
`;

// A card: our tokens for the surface, the line and the ink; a size group and a boolean variant;
// in dark, a raised surface and a stronger line instead of the shadow.
const Card = tiwi(Column)`
  gap-1
  w-60
  rounded-xl
  corner-continuous
  bg-surface-1
  border
  border-line-1
  shadow-sm

  dark:bg-surface-2
  dark:border-line-2
  dark:shadow-none

  ${{
    size: {
      regular: `p-4`,
      compact: `p-2.5`,
    },
    warning: `
      bg-notice-fill
      border-notice-line
      dark:bg-notice-fill
      dark:border-notice-line
    `,
    $defaultVariants: { size: "regular" },
  }}
`;

const CardTitle = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const CardBody = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal

  ${{
    warning: `text-notice-text`,
  }}
`;

//
// Component.
//

export const Cards: FC = () => {
  return (
    <Layout>
      <Card>
        <CardTitle>Backups</CardTitle>
        <CardBody>Last backup two hours ago.</CardBody>
      </Card>
      <Card $size="compact" $warning>
        <CardTitle>Disk almost full</CardTitle>
        <CardBody $warning>2 GB left on this disk.</CardBody>
      </Card>
    </Layout>
  );
};
// example:end
