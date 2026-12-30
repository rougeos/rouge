import type {FC, ReactNode} from "react";
import tiwi from "tiwi";

//
// Props.
//

interface SectionContainerProps {
  readonly width?: "narrow" | "default" | "wide";
  readonly spacing?: "compact" | "default" | "hero";
  readonly surface?: "primary" | "subtle";
  readonly hasTopBorder?: boolean;
  readonly ariaLabel?: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Section = tiwi.section`
  ${{
    $defaultVariants: {
      surface: "primary",
    },
    surface: {
      primary: `
        bg-surface-1
      `,
      subtle: `
        bg-surface-2
      `,
    },
    bordered: `
      border-line-0
      border-t
    `,
  }}
`;

const Inner = tiwi.div`
  mx-auto
  w-full
  px-4
  sm:px-6

  ${{
    $defaultVariants: {
      width: "default",
      spacing: "default",
    },
    width: {
      narrow: `
        max-w-3xl
      `,
      default: `
        max-w-5xl
      `,
      wide: `
        max-w-6xl
      `,
    },
    spacing: {
      compact: `
        py-8
        sm:py-12
      `,
      default: `
        py-12
        sm:py-20
      `,
      hero: `
        pt-10
        pb-10
        sm:pt-16
        sm:pb-14
        md:pt-20
        md:pb-16
      `,
    },
  }}
`;

//
// Component.
//

export const SectionContainer: FC<SectionContainerProps> = props => {
  const {width, spacing, surface, hasTopBorder, ariaLabel, children} = props;

  return (
    <Section $surface={surface} $bordered={hasTopBorder} aria-label={ariaLabel}>
      <Inner $width={width} $spacing={spacing}>
        {children}
      </Inner>
    </Section>
  );
};
