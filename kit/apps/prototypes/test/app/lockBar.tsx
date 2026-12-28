// The lock screen's layout D under test (test/lock_screen.py, lock_bar_checks), as the owner settled
// it (T310): one person in the middle, every control and the people in one bar at the top right,
// over the gold in the chosen person's color, a laptop's bar, "Signed in" under the field, the
// screen's corners rounded at 16 pt. Eight people, so that the bar's "+n" menu is there too; frozen
// so that the window comes to rest, at 1440 by 900, or as high as LOCK_H says (a low display).
import { render } from "@rouge-kit/react";
import { LockScreen } from "../../lock-screen/lockScreen.tsx";
import { usersOf } from "../../lock-screen/users.ts";

render(<LockScreen design="d" users={usersOf(8)} w={1440} h={Number(process.env.LOCK_H ?? 900)} background="gold" color={undefined} speed={1} density="medium" isFrozen cornerRadius={16} initialChosen={0} machine="laptop" sessionPlace="field" />);
