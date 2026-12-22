// Synthetic window for focus and accessibility tests. The switch stays mounted
// and focusable as the separate process confirms, refuses or stops replying.
import type { FC } from "react";
import { Column, Switch } from "@rouge-kit/components";
import { Select, t, Tr } from "@rouge-kit/intl";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Deployment } from "./deployment.tsx";
import { useTrial } from "./useTrial.ts";

//
// Style.
//

const Page = tiwi(Column)`
  p-4
  gap-2
`;

const Status = tiwi.text`
  text-primary
`;

//
// Component.
//

export const Host: FC = () => {
  const { isChecked, status, change } = useTrial();
  return (
    <Page>
      <Switch label={t`Mail`} isChecked={isChecked} testID="mail" onChange={change} />
      <Status testID="status">
        <Tr><Select value={status} off="Off" on="On" pending="Pending" refused="Refused" unavailable="Unavailable" other="Loading" /></Tr>
      </Status>
    </Page>
  );
};

render(process.env.TRIAL_INSTALLER ? <Deployment /> : <Host />);
