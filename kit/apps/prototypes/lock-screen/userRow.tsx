// A row of people on the lock screen (T205), centered: as many as fit at the row's picture size,
// and when they do not all fit, the part around the chosen one with a "n more" tile at each end
// that has people beyond it (a press on it chooses the nearest of them; the arrow keys walk past the
// end the same way). A group named "Users"; each person a button (userTile.tsx).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { usePressable } from "@rouge-kit/components";
import { UserTile } from "./userTile.tsx";
import { AVATAR, TILE_W, type AvatarSize, type RowWindow } from "./metrics.ts";
import type { LockUser } from "./users.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface UserRowProps {
  readonly users: readonly LockUser[];
  /** The chosen person's index, or undefined while nobody is chosen (all drawn alike). */
  readonly chosen: number | undefined;
  readonly size: AvatarSize;
  readonly window: RowWindow;
  readonly onChoose: (index: number) => void;
}

interface MoreTileProps {
  readonly count: number;
  readonly size: AvatarSize;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
`;

const More = tiwi.view`
  flex
  flex-col
  items-center
  py-2
  rounded-2xl
  corner-continuous
`;

const MoreDisc = tiwi.view`
  flex
  items-center
  justify-center
  rounded-full
  bg-white/15
  border-hairline
  border-white/30
`;

const MoreText = tiwi.text`
  text-sm
  font-semibold
  text-white
`;

//
// Component.
//

const MoreTile: FC<MoreTileProps> = props => {
  const { count, size, testID, onPress } = props;
  const host = usePressable({ label: strings.moreUsers(count), onPress, testID });
  const d = AVATAR[size].d;

  return (
    <More role={host.role} aria-label={host["aria-label"]} aria-expanded={host["aria-expanded"]} aria-haspopup={host["aria-haspopup"]} disabled={host.disabled} focusable={false} forceState={host.forceState} testID={host.testID} onPress={host.onPress} onTrack={host.onTrack} style={{ w: TILE_W[size] }}>
      <MoreDisc role="none" style={{ w: d, h: d, mt: 4 }}>
        <MoreText role="none">{`+${count}`}</MoreText>
      </MoreDisc>
    </More>
  );
};

export const UserRow: FC<UserRowProps> = props => {
  const { users, chosen, size, window: win, onChoose } = props;
  const shown = users.slice(win.start, win.start + win.count);

  return (
    <Layout role="group" aria-label={strings.users} testID="lock-users">
      {win.before > 0 ? <MoreTile count={win.before} size={size} testID="lock-more-before" onPress={() => onChoose(win.start - 1)} /> : null}
      {shown.map((u, i) => (
        <UserTile key={u.id} user={u} size={size} isChosen={chosen === win.start + i} isEqual={chosen === undefined} testID={`lock-user-${u.id}`} onPress={() => onChoose(win.start + i)} />
      ))}
      {win.after > 0 ? <MoreTile count={win.after} size={size} testID="lock-more-after" onPress={() => onChoose(win.start + win.count)} /> : null}
    </Layout>
  );
};
