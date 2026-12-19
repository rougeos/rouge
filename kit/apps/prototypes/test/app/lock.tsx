// The lock screen under test (test/behaviour.py, lock_checks): candidate A with three people over
// the light bands, frozen so that the window comes to rest, at 1440 by 900.
import { render } from "@rouge-kit/react";
import { LockScreen } from "../../lock-screen/lockScreen.tsx";
import { usersOf } from "../../lock-screen/users.ts";

render(<LockScreen design="a" users={usersOf(3)} w={1440} h={900} background="bands" color={undefined} speed={1} density="medium" isFrozen cornerRadius={0} initialChosen={0} />);
