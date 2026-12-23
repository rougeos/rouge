// The test driver advances the installer only after inspecting each snapshot.
import type { FC } from "react";
import { Button, Column, Switch } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useDeployment } from "./useDeployment.ts";

//
// Style.
//

const Panel = tiwi(Column)`
  gap-2
  p-4
`;

const Label = tiwi.text`
  text-primary
`;

//
// Component.
//

export const Deployment: FC = () => {
  const { snapshot, isFinished } = useDeployment();
  return (
    <Panel>
      {snapshot?.rows.includes("mail") && <Switch testID="mail" label={t`Mail`} isChecked={snapshot.isChecked} isDisabled />}
      {snapshot?.rows.includes("calendar") && <Label testID="calendar"><Tr>Calendar</Tr></Label>}
      {snapshot?.result === "mail" && <Label testID="hit"><Tr>Mail result</Tr></Label>}
      {snapshot?.result === "calendar" && <Label testID="hit"><Tr>Calendar result</Tr></Label>}
      {isFinished ? <Label testID="finished"><Tr>Finished</Tr></Label> :
        snapshot && <Button testID="next" onPress={snapshot.advance}><Tr>Continue</Tr></Button>}
    </Panel>
  );
};
