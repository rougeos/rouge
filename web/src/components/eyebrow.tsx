import type {FC, ReactNode} from "react";
import tiwi from "tiwi";

//
// Props.
//

interface EyebrowProps {
  readonly tone?: "secondary" | "primary";
  readonly hasAccentDot?: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Label = tiwi.p`
  inline-flex
  items-center
  gap-2
  text-xs
  font-medium

  ${{
    $defaultVariants: {
      tone: "secondary",
    },
    tone: {
      secondary: `
        text-secondary
      `,
      primary: `
        text-primary
      `,
    },
  }}
`;

const Dot = tiwi.span`
  bg-accent
  h-2
  w-2
  shrink-0
  rounded-full
`;

//
// Component.
//

export const Eyebrow: FC<EyebrowProps> = props => {
  const {tone, hasAccentDot, children} = props;

  return (
    <Label $tone={tone}>
      {hasAccentDot ? <Dot aria-hidden="true" /> : undefined}
      <span>{children}</span>
    </Label>
  );
};
