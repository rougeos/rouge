// A person's picture (their initials, until they choose one): in the sidebar in the place of an
// area's tile, in a list of people, and at the top of their account.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface PersonDiscProps {
  readonly initials: string;
  readonly size: "tiny" | "small" | "large";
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
      tiny: "size-5",
      small: "size-7",
      large: "size-10",
    },
  }}
`;

const Initials = tiwi.text`
  font-semibold
  text-white

  ${{
    size: {
      tiny: "text-[9px]",
      small: "text-[11px]",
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
