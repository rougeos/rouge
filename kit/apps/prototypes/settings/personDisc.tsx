// A person's picture (their initials, until they choose one): in the sidebar's first row, in a list
// of people, and at the top of their account.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface PersonDiscProps {
  readonly initials: string;
  readonly size: "small" | "medium" | "large";
}

//
// Style.
//

const Disc = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  rounded-full
  bg-linear-to-b
  from-[#B9C0C8]
  to-[#7E858E]

  ${{
    size: {
      small: "size-7",
      medium: "size-8",
      large: "size-10",
    },
  }}
`;

const Initials = tiwi.text`
  font-semibold
  text-white

  ${{
    size: {
      small: "text-[11px]",
      medium: "text-[12px]",
      large: "text-sm",
    },
  }}
`;

//
// Component.
//

export const PersonDisc: FC<PersonDiscProps> = props => {
  const { initials, size } = props;

  return <Disc role="none" $size={size}><Initials role="none" $size={size}>{initials}</Initials></Disc>;
};
