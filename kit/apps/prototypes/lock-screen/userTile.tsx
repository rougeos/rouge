// One person on the lock screen (T205): their picture and name, and "Signed in" under the name when
// a session of theirs is open behind the screen (D22). A button named by the person's name (and
// the session), which chooses them. The chosen one wears a white ring round the picture; the
// others are drawn at 70% so that the chosen one leads. Nothing changes on hover: the ring says
// who is chosen and the keyboard's ring says where the keys are, and a third look under the pointer
// would compete with both (the owner's rule for ordinary controls, kept here on purpose). A press
// is not animated. It takes no keyboard focus (from the keyboard, Left and Right in the password
// field choose).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { usePressable } from "@rouge-kit/components";
import { Avatar } from "./avatar.tsx";
import { AVATAR, TILE_W, type AvatarSize } from "./metrics.ts";
import type { LockUser } from "./users.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface UserTileProps {
  readonly user: LockUser;
  readonly size: AvatarSize;
  readonly isChosen?: boolean;
  /** Drawn at full strength although not chosen (a row where nobody is chosen yet). */
  readonly isEqual?: boolean;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Tile = tiwi.view`
  flex
  flex-col
  items-center
  gap-2
  py-2
  rounded-2xl
  corner-continuous

  ${{
    dim: `opacity-70`,
  }}
`;

const Ring = tiwi.view`
  flex
  items-center
  justify-center
  rounded-full
  border-2

  ${{
    chosen: {
      yes: `border-white/90`,
      no: `border-transparent`,
    },
  }}
`;

const Name = tiwi.text`
  font-semibold
  text-white
  truncate

  ${{
    size: {
      regular: `text-sm`,
      compact: `text-xs`,
    },
  }}
`;

const Session = tiwi.text`
  text-white/70

  ${{
    size: {
      regular: `text-xs`,
      compact: `text-[11px]`,
    },
  }}
`;

//
// Component.
//

export const UserTile: FC<UserTileProps> = props => {
  const { user, size, isChosen, isEqual, testID, onPress } = props;
  const host = usePressable({ label: strings.userLabel(user.name, user.isSignedIn), onPress, testID });
  const ring = AVATAR[size].d + 8;
  const text = size === "tiny" ? "compact" : "regular";

  return (
    <Tile role={host.role} aria-label={host["aria-label"]} aria-expanded={host["aria-expanded"]} aria-haspopup={host["aria-haspopup"]} disabled={host.disabled} focusable={false} forceState={host.forceState} testID={host.testID} onPress={host.onPress} onTrack={host.onTrack} aria-selected={isChosen} style={{ w: TILE_W[size] }} $dim={!isChosen && !isEqual}>
      <Ring role="none" style={{ w: ring, h: ring }} $chosen={isChosen ? "yes" : "no"}>
        <Avatar name={user.name} color={user.color} size={size} />
      </Ring>
      <Name role="none" style={{ max_w: TILE_W[size] - 8 }} $size={text}>{user.name}</Name>
      {user.isSignedIn ? <Session role="none" $size={text}>{strings.signedIn}</Session> : null}
    </Tile>
  );
};
