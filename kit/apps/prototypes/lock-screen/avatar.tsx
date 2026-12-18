// A person's picture on the lock screen (T205): a disc of their color with their initials in white,
// drawn by us (no photographs in the prototype). The account card (D111) would give a real picture.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { initialsOf } from "./users.ts";
import { shade } from "./palette.ts";
import { AVATAR, type AvatarSize } from "./metrics.ts";

//
// Props.
//

interface AvatarProps {
  readonly name: string;
  readonly color: string;
  readonly size: AvatarSize;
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
  border-hairline
  border-white/30
`;

const Initials = tiwi.text`
  text-white
  font-semibold
`;

//
// Component.
//

export const Avatar: FC<AvatarProps> = props => {
  const { name, color, size } = props;
  const s = AVATAR[size];

  return (
    <Disc role="none" style={{ w: s.d, h: s.d, grad: { a: 180, s: [[0, color], [1, shade(color, 0.3)]] } }}>
      <Initials role="none" style={{ size: s.text, lh: s.text * 1.2 }}>{initialsOf(name)}</Initials>
    </Disc>
  );
};

