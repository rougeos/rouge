import { useState } from "react";
import { Checkbox, Column, Switch } from "@rouge-kit/components";

export function Notifications() {
  const [sounds, setSounds] = useState(true);
  const [badges, setBadges] = useState(false);
  return (
    <Column $gap="2" $align="start">
      <Switch isChecked={sounds} onChange={setSounds}>Play sounds</Switch>
      <Checkbox isChecked={badges} onChange={setBadges}>Show badges</Checkbox>
    </Column>
  );
}
