import type {FC, ReactNode} from "react";
import tiwi from "tiwi";

//
// Props.
//

interface BentoGridProps {
  readonly columns?: "2" | "3";
  readonly isCompact?: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Grid = tiwi.div`
  grid
  grid-cols-1
  gap-4
  sm:gap-5

  ${{
    $defaultVariants: {
      columns: "3",
    },
    columns: {
      "2": `
        md:grid-cols-2
      `,
      "3": `
        sm:grid-cols-2
        lg:grid-cols-3
      `,
    },
    compact: `
      gap-3
      sm:gap-4
    `,
  }}
`;

//
// Component.
//

export const BentoGrid: FC<BentoGridProps> = props => {
  const {columns, isCompact, children} = props;

  return (
    <Grid $columns={columns} $compact={isCompact}>
      {children}
    </Grid>
  );
};
