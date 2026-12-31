import { useState, type FC } from "react";
import { Button, Checkbox, Column, Dialog, List, PasswordInput, Row } from "@rouge-kit/components";
import { wifi, wifiOff } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { foreignName, type Network } from "@rouge-kit/system";
import { SetupPanel } from "./setupPanel.tsx";
import { useSetupNetwork } from "./useSetupNetwork.ts";

//
// Props.
//

interface SetupNetworkProps {
  readonly isLarge: boolean;
  readonly isStrong: boolean;
  readonly network: Network | undefined;
  readonly onBack: () => void;
  readonly onContinue?: () => void;
}

//
// Style.
//

const Networks = tiwi(Column)`
  h-[192px]
  p-2
  bg-fill-1
  rounded-xl
  corner-continuous
`;

const Status = tiwi(Row)`
  items-center
  justify-center
  gap-controls
`;

const Note = tiwi.text`
  text-sm
  text-secondary-solid
  text-center
  whitespace-normal
`;

//
// Component.
//

export const SetupNetwork: FC<SetupNetworkProps> = props => {
  const { isLarge, isStrong, network, onBack, onContinue } = props;
  const { state, nearby, rows, prompt, password, needsPassword, isJoining, result,
    choose, join, dismiss, checkAgain } = useSetupNetwork(network);
  const [isRevealed, setRevealed] = useState(false);
  const [isOffline, setOffline] = useState(false);
  const radio = state.kind === "value" ? state.value.wifi : undefined;
  const counts = new Map<string, number>();
  const items = rows.map(row => {
    const { target, isConnected } = row;
    const name = foreignName(target.name.text) ?? t.string`Unnamed network`;
    const number = (counts.get(name) ?? 0) + 1;
    counts.set(name, number);
    const isSupported = target.security === "password" || target.security === "open";
    return {
      id: row.id,
      title: number > 1 ? t`${name} (${number})` : name,
      icon: wifi,
      accessory: isConnected ? t.string`Connected` : !isSupported ? t.string`Unsupported security`
        : target.security === "password" ? t.string`Secured` : t.string`No password`,
      isDisabled: !isConnected && (!isSupported || isJoining || !!radio?.joining),
    };
  });
  const connected = rows.find(row => row.isConnected);
  const selected = isOffline || !connected ? "offline" : connected.id;
  const name = items.find(item => item.id === prompt?.id)?.title;
  const error = !password.isEmpty || isJoining ? undefined
    : result?.kind === "notJoined" && result.reason === "wrongPassword" ? t`The password is incorrect.`
    : result?.kind === "needsPassword" ? t`Enter the password.` : undefined;
  const note = isJoining || radio?.joining ? t`Joining the network…`
    : result?.kind === "notKnown" ? t`The network service couldn’t confirm the change.`
    : result?.kind === "unavailable" ? t`The network service couldn’t make the change right now.`
    : result?.kind === "refused" && result.reason === "changed" ? t`The saved network changed. Choose a network again.`
    : result?.kind === "refused" && result.reason === "full" ? t`There’s no room to save another network.`
    : result?.kind === "refused" || (result?.kind === "notJoined" && !prompt) ? t`Couldn’t join the network.`
    : result?.kind === "done" && !result.isSaved ? t`The network settings couldn’t be saved.`
    : state.kind !== "value" ? t`Wi-Fi status unknown`
    : !radio ? t`No Wi-Fi device detected`
    : radio.heldOffBy || !radio.isOn ? t`Wi-Fi is off.`
    : nearby?.kind === "ended" ? t`Nearby networks unavailable`
    : nearby?.kind === "asking" || nearby?.isLooking ? t`Looking for networks…`
    : nearby && !nearby.isComplete ? t`Only the strongest signals are shown.`
    : !rows.length ? t`No networks found` : undefined;

  const submit = () => {
    join();
    setRevealed(false);
  };

  return (
    <>
      <SetupPanel
        page="network"
        icon={wifi}
        title={t`Wi-Fi`}
        description={t`Choose a network or continue offline.`}
        isLarge={isLarge}
        isStrong={isStrong}
        onBack={onBack}
        onContinue={onContinue}
      >
        <Networks>
          <List
            label={t`Wi-Fi`}
            size="large"
            rowHeight={34}
            testID="setup-network"
            selected={[selected]}
            items={[...items, { id: "offline", title: t`Continue Offline`, icon: wifiOff }]}
            onSelectionChange={([id]) => {
              if (id === "offline") {
                setOffline(true);
                return;
              }
              const row = rows.find(item => item.id === id);
              if (row) {
                setOffline(false);
                setRevealed(false);
                choose(row);
              }
            }}
          />
        </Networks>
        {note ? (
          <Status>
            <Note role="status" testID="setup-network-status">{note}</Note>
            {checkAgain ? <Button testID="setup-scan" onPress={checkAgain}><Tr>Check Again</Tr></Button> : undefined}
          </Status>
        ) : undefined}
      </SetupPanel>
      {prompt ? (
        <Dialog
          title={t`Join Wi-Fi Network`}
          description={needsPassword ? t`Enter the password for “${name}”.` : t`Join “${name}”?`}
          confirmLabel={isJoining ? t`Joining…` : t`Join`}
          cancelLabel={isJoining ? t`Close` : t`Cancel`}
          isConfirmDisabled={isJoining || (needsPassword && password.isEmpty)}
          testID="setup-join"
          onConfirm={submit}
          onCancel={dismiss}
        >
          {needsPassword ? (
            <PasswordInput label={t`Password`} placeholder={t`Password`} password={password} error={error}
              isRevealed={isRevealed && !isJoining} isDisabled={isJoining} shouldAutoFocus testID="setup-wifi-password"
              onSubmit={submit} onCancel={dismiss} />
          ) : undefined}
          {needsPassword ? (
            <Checkbox isChecked={isRevealed} isDisabled={isJoining} testID="setup-show-password"
              onChange={setRevealed}>{t`Show Password`}</Checkbox>
          ) : undefined}
        </Dialog>
      ) : undefined}
    </>
  );
};
