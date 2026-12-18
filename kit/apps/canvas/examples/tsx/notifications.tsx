// example:start
import { useState, type FC } from "react";
import { Checkbox, Column, Switch } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-2
`;

//
// Component.
//

export const Notifications: FC = () => {
  const [shouldPlaySounds, setShouldPlaySounds] = useState(true);
  const [shouldShowBadges, setShouldShowBadges] = useState(false);

  return (
    <Layout>
      <Switch isChecked={shouldPlaySounds} onChange={setShouldPlaySounds}>Play sounds</Switch>
      <Checkbox isChecked={shouldShowBadges} onChange={setShouldShowBadges}>Show badges</Checkbox>
    </Layout>
  );
};
// example:end
