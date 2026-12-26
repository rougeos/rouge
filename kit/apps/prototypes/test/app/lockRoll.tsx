// The lock screen's clock rolling to the next minute (test/lock_screen.py, lock_roll_checks; T310):
// the settled design, layout D over the gold with the time lit by the scene, at 10:29; a button
// at the bottom left moves it on a minute, so that two digits roll (10:29 to 10:30). Over the gold
// the scene draws the time from a mask of the time's box, and a digit outside the box would be cut
// there: the check records each frame of the roll and sees every digit inside the box.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "@rouge-kit/components";
import { LockScreen } from "../../lock-screen/lockScreen.tsx";
import { usersOf } from "../../lock-screen/users.ts";

//
// Style.
//

const Layout = tiwi.view`
  relative
  w-full
  h-full
`;

const Corner = tiwi.view`
  absolute
  start-6
  bottom-6
`;

//
// Component.
//

const App: FC = () => {
  const [minutes, setMinutes] = useState(10 * 60 + 29);

  return (
    <Layout>
      <LockScreen design="d" users={usersOf(3)} w={1440} h={900} background="gold" color={undefined} speed={1} density="medium" isFrozen cornerRadius={16} initialChosen={0} machine="laptop" sessionPlace="field" minutes={minutes} />
      <Corner role="none">
        <Button testID="lock-roll-next" onPress={() => setMinutes(m => m + 1)}>Next Minute</Button>
      </Corner>
    </Layout>
  );
};

render(<App />);
