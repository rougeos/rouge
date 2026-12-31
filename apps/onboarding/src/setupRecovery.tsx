import { useState, type FC } from "react";
import { Checkbox, Column, Dialog, Row } from "@rouge-kit/components";
import { keyRound } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { mayConfirm } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { FirstAccount } from "@rouge-kit/system/first-account";
import { SetupPanel } from "./setupPanel.tsx";

//
// Props.
//

interface SetupRecoveryProps {
  readonly account: Extract<FirstAccount, { kind: "key" }>;
  readonly isLarge: boolean;
  readonly isStrong: boolean;
}

//
// Style.
//

const Options = tiwi(Column)`
  p-4
  gap-3
  bg-fill-1
  rounded-xl
  corner-continuous
`;

const Note = tiwi.text`
  text-sm
  text-primary
  text-center
  whitespace-normal

  ${{ large: "text-base" }}
`;

const Code = tiwi.text`
  font-mono
  text-primary
  text-center
  text-lg
  whitespace-normal
`;

const Confirmation = tiwi(Row)`
  justify-center
`;

//
// Component.
//

export const SetupRecovery: FC<SetupRecoveryProps> = props => {
  const { account, isLarge, isStrong } = props;
  const [hasKeptKey, setKeptKey] = useState(false);
  const [isLeaving, setLeaving] = useState(false);
  const confirm = () => {
    if (mayConfirm() && !isLeaving && hasKeptKey) {
      account.confirm();
    }
  };

  return (
    <SetupPanel page="recovery" icon={keyRound} title={t`Save your recovery key`}
      description={t`Keep a copy somewhere safe away from this computer. You’ll need it if you forget your password.`}
      isLarge={isLarge} isStrong={isStrong} onBack={() => setLeaving(true)} onContinue={hasKeptKey ? confirm : undefined}>
      <Options>
        <Note $large={isLarge}><Tr>Shown only during setup</Tr></Note>
        <Code>{account.recoveryKey}</Code>
      </Options>
      <Confirmation>
        <Checkbox size="large" isChecked={hasKeptKey} testID="setup-kept"
          onChange={setKeptKey}>{t`I’ve saved my recovery key`}</Checkbox>
      </Confirmation>
      {isLeaving && (
        <Dialog title={t`Go back to account setup?`} description={t`This recovery key will no longer work.`}
          confirmLabel={t`Go Back`} isDestructive testID="setup-discard" onCancel={() => setLeaving(false)}
          onConfirm={() => {
            if (mayConfirm()) {
              account.leave();
            }
          }} />
      )}
    </SetupPanel>
  );
};
