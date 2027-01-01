import { useLayoutEffect, type FC } from "react";
import { Button, Dialog, Icon, PasswordInput, Section, SectionRow, Switch } from "@rouge-kit/components";
import { wifi, wifiHigh, wifiLow } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { isolated, type Network } from "@rouge-kit/system";
import { AreaTile } from "./areaTile.tsx";
import { useWifi, type WifiRow } from "./useWifi.ts";
import { useSettingsDialog } from "./useSettingsDialog.ts";

//
// Constants.
//

const SIGNAL = { 1: wifiLow, 2: wifiHigh, 3: wifi };

//
// Props.
//

interface WifiPageProps {
  readonly network: Network;
}

//
// Component.
//

function networkName({ target, number }: WifiRow) {
  const name = isolated(target.name.text);
  return number > 1 ? t`${name} (${number})` : name;
}

export const WifiPage: FC<WifiPageProps> = props => {
  const { network } = props;
  const { value, nearby, rows, pending, answer, prompt, password, invalid,
    onSwitch, onLeave, onJoin, onSubmit, onCancel, onCheck } = useWifi(network);
  const radio = value.kind === "value" ? value.value.wifi : undefined;
  const picture = <AreaTile area="wifi" hasNoBattery={false} isLarge />;
  const detail = radio?.heldOffBy === "switch" ? t`Turn on the computer’s Wi-Fi switch.`
    : radio?.heldOffBy ? t`Wi-Fi can’t be turned on here.`
    : !radio?.isOn ? t`Off`
    : !radio.joined && !radio.joining ? t`Not connected` : undefined;
  const note = pending === "switch" ? t`Changing Wi-Fi…`
    : pending === "leave" ? t`Leaving the network…`
    : pending === "join" && !radio?.joining ? t`Joining the network…`
    : answer?.kind === "notKnown" ? t`The network service couldn’t confirm the change.`
    : answer?.kind === "unavailable" ? t`The network service couldn’t make the change right now.`
    : answer?.kind === "refused" ? (answer.reason === "notAllowed" ? t`You can’t change Wi-Fi settings.`
      : answer.reason === "changed" ? t`The saved network changed. Choose a network again.`
      : answer.reason === "full" ? t`There’s no room to save another network.` : t`The network service refused the change.`)
    : answer?.kind === "notJoined" ? (answer.reason === "wrongPassword" ? t`The password is incorrect.`
      : answer.reason === "outOfReach" ? t`The network is out of range.`
      : answer.reason === "noAddress" ? t`The network didn’t assign an address.` : t`Couldn’t join the network.`)
    : answer?.kind === "needsPassword" ? t`This network needs a password.`
    : answer?.kind === "done" && "isSaved" in answer && !answer.isSaved ? t`The network settings couldn’t be saved.`
    : undefined;
  const name = prompt && networkName(prompt);
  const error = !invalid || !password.isEmpty ? undefined
    : invalid === "wrong" ? t`The password is incorrect.`
    : invalid === "value" ? t`Check the password and try again.` : t`Enter the password.`;
  useLayoutEffect(() => {
    if (invalid) {
      password.focus();
    }
  }, [invalid, password]);

  useSettingsDialog(!!prompt);
  return (
    <>
      <Section note={note} isStatus testID="settings-wifi">
        {radio ? (
          <SectionRow label={t`Wi-Fi`} detail={detail} picture={picture} isLabelOfControl testID="settings-wifi-status">
            <Switch label={t`Wi-Fi`} isChecked={radio.isOn && !radio.heldOffBy} isDisabled={!onSwitch}
              testID="settings-wifi-switch" onChange={onSwitch} />
          </SectionRow>
        ) : (
          <SectionRow label={value.kind === "noService" ? t`Network service unavailable`
            : value.kind === "unknown" ? t`Wi-Fi status unknown` : t`No Wi-Fi device detected`}
            picture={picture} isStatus testID="settings-wifi-status" />
        )}
        {radio?.joined && (
          <SectionRow label={isolated(radio.joined.name.text)} detail={t`Connected`}
            picture={<Icon icon={SIGNAL[radio.joined.bars]} size={20} />} testID="settings-wifi-connected">
            <Button isDisabled={!onLeave} testID="settings-wifi-leave" onPress={onLeave}><Tr>Leave</Tr></Button>
          </SectionRow>
        )}
        {radio?.joining && (
          <SectionRow label={isolated(radio.joining.name.text)} detail={t`Joining…`} isStatus testID="settings-wifi-joining" />
        )}
      </Section>
      {nearby && (
        <Section title={t`Nearby Networks`} note={nearby.kind === "list" && !nearby.isComplete ? t`Only the strongest signals are shown.` : undefined}
          testID="settings-wifi-nearby">
          {rows.map((row, index) => {
            const { target } = row;
            const label = networkName(row);
            const security = target.security === "open" ? (target.savedId ? t`Saved, open network` : t`Open network`)
              : target.security !== "password" ? t`Unsupported security`
              : target.hasWrongPassword ? t`New password required` : target.savedId ? t`Saved, password protected` : t`Password required`;

            return (
              <SectionRow key={row.key} label={label} detail={security} picture={<Icon icon={SIGNAL[target.bars]} size={20} />}
                testID={`settings-wifi-network-${index}`}>
                <Button label={t`Join ${label}`} description={security} isDisabled={!row.canJoin || !!pending}
                  testID={`settings-wifi-join-${index}`} onPress={() => onJoin(row)}><Tr>Join</Tr></Button>
              </SectionRow>
            );
          })}
          {nearby.kind === "ended" ? (
            <SectionRow label={nearby.reason === "notAllowed" ? t`You can’t see nearby networks.` : t`Nearby networks unavailable`}
              isStatus testID="settings-wifi-unavailable">
              <Button testID="settings-wifi-check" onPress={onCheck}><Tr>Check Again</Tr></Button>
            </SectionRow>
          ) : nearby.kind === "asking" || nearby.isLooking ? (
            <SectionRow label={t`Looking for networks…`} isStatus testID="settings-wifi-looking" />
          ) : rows.length === 0 && (
            <SectionRow label={t`No other networks found`} isStatus testID="settings-wifi-empty" />
          )}
        </Section>
      )}
      {prompt && (
        <Dialog title={t`Join Wi-Fi Network`} description={t`Enter the password for “${name}”.`}
          confirmLabel={pending ? t`Joining…` : t`Join`} cancelLabel={pending ? t`Close` : t`Cancel`} isConfirmDisabled={!!pending}
          testID="settings-wifi-dialog" onConfirm={onSubmit} onCancel={onCancel}>
          <PasswordInput label={t`Password`} password={password} placeholder={t`Password`} error={error} isDisabled={!!pending}
            shouldAutoFocus testID="settings-wifi-password" onSubmit={onSubmit} />
        </Dialog>
      )}
    </>
  );
};
