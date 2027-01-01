import type { FC } from "react";
import { Button, Dialog, Section, SectionRow, Switch } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { deviceName, quotedDeviceName, type Bluetooth } from "@rouge-kit/system/bluetooth";
import { AreaTile } from "./areaTile.tsx";
import { linkAction, useBluetoothPage } from "./useBluetoothPage.ts";
import { useSettingsDialog } from "./useSettingsDialog.ts";

//
// Props.
//

export interface BluetoothPageProps {
  readonly bluetooth: Bluetooth;
}

//
// Component.
//

export const BluetoothPage: FC<BluetoothPageProps> = props => {
  const { bluetooth } = props;
  const { value, isOn, pending, failure, warning, onPower, onDevice, onConfirm, onCancel } = useBluetoothPage(bluetooth);
  useSettingsDialog(!!warning);
  const details = value.kind === "value" ? value.value : undefined;
  const picture = <AreaTile area="bluetooth" hasNoBattery={false} isLarge />;
  const note = pending?.kind === "power" ? (pending.isOn ? t`Turning Bluetooth on…` : t`Turning Bluetooth off…`)
    : failure?.kind === "notKnown" ? t`The Bluetooth service did not confirm the change.`
    : failure?.kind === "refused" ? t`The Bluetooth service refused the change.`
    : failure?.kind === "unavailable" ? t`Couldn’t change Bluetooth settings. Try again later.`
    : undefined;
  const target = warning?.change.kind === "disconnect" ? quotedDeviceName(warning.change.device) : undefined;
  const loss = warning?.losesKeyboard && warning.losesPointer ? t`Your keyboard and mouse or trackpad will stop working.`
    : warning?.losesKeyboard ? t`Your keyboard will stop working.` : t`Your mouse or trackpad will stop working.`;

  return (
    <>
      <Section note={note} isStatus testID="settings-bluetooth">
        {isOn === undefined ? (
          <SectionRow label={value.kind === "noService" ? t`Bluetooth service unavailable`
            : details?.power === "noAdapter" ? t`No Bluetooth adapter` : t`Bluetooth status unknown`}
            picture={picture} isStatus testID="settings-bluetooth-status" />
        ) : (
          <SectionRow label={t`Bluetooth`} detail={details?.power === "offBySwitch" ? t`Turned off by a hardware switch.`
            : details?.power === "onForKeyboard" ? t`On because no other keyboard is connected.` : undefined}
            picture={picture} isLabelOfControl testID="settings-bluetooth-power-row">
            <Switch label={t`Bluetooth`} isChecked={isOn} isDisabled={!onPower} testID="settings-bluetooth-power" onChange={onPower} />
          </SectionRow>
        )}
      </Section>
      {isOn && details && (
        <Section title={t`Paired Devices`} testID="settings-bluetooth-devices">
          {details.devices.length === 0 && <SectionRow label={t`No paired devices`} testID="settings-bluetooth-empty" />}
          {details.devices.map((device, index) => {
            const action = linkAction(device);
            const name = quotedDeviceName(device);
            const changing = pending && pending.kind !== "power" && pending.device.device === device.device ? pending.kind : undefined;
            const detail = changing === "disconnect" ? t`Disconnecting…`
              : changing === "connect" || device.link === "connecting" ? t`Connecting…`
              : device.link === "connected" ? t`Connected`
              : device.link === "notKnown" ? t`Connection status unknown`
              : device.hasFailed ? t`Couldn’t connect` : t`Not connected`;

            return (
              <SectionRow key={device.device} label={deviceName(device)} detail={detail}
                value={device.battery !== undefined ? t`${device.battery}%` : undefined}
                isStatus testID={`settings-bluetooth-device-${index}`}>
                {action && (
                  <Button key={action} label={action === "connect" ? t`Connect to ${name}` : t`Disconnect ${name}`}
                    isDisabled={!!pending || !!warning} testID={`settings-bluetooth-action-${index}`} onPress={() => onDevice(device)}>
                    {action === "connect" ? <Tr>Connect</Tr> : <Tr>Disconnect</Tr>}
                  </Button>
                )}
              </SectionRow>
            );
          })}
        </Section>
      )}
      {warning && (
        <Dialog title={target === undefined ? t`Turn Bluetooth Off?` : t`Disconnect Device?`}
          description={target === undefined ? loss : t`Disconnect ${target}? ${loss}`}
          confirmLabel={target === undefined ? t`Turn Off Anyway` : t`Disconnect Anyway`}
          isDestructive testID="settings-bluetooth-warning" onConfirm={onConfirm} onCancel={onCancel} />
      )}
    </>
  );
};
