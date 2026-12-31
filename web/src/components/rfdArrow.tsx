import type {FC} from "react";
import tiwi from "tiwi";

//
// Props.
//

interface RfdArrowProps {
  readonly direction: "previous" | "next";
}

//
// Style.
//

const Arrow = tiwi.svg`
  inline-block
  size-3
  align-middle
  rtl:rotate-180
`;

//
// Component.
//

export const RfdArrow: FC<RfdArrowProps> = props => {
  const {direction} = props;

  return (
    <Arrow
      aria-hidden="true"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.5}
    >
      <path
        d={
          direction === "previous"
            ? "M7 3 2 8l5 5M2 8h12"
            : "M9 3l5 5-5 5M14 8H2"
        }
      />
    </Arrow>
  );
};
