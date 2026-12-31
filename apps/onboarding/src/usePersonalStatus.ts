// Read the same status sources as computer setup, without starting a first-account operation.
import { controller } from "@rouge-kit/react";
import {
  keyboardLayouts, layoutName, network, power, useSystemValue,
  type AccountKeyboard, type Battery, type NetworkConnection,
} from "@rouge-kit/system";

//
// Types.
//

export interface PersonalStatusController {
  readonly layout: string | undefined;
  readonly battery: Battery | undefined;
  readonly connection: NetworkConnection | undefined;
}

//
// Controller.
//

export const usePersonalStatus = controller(function usePersonalStatus(
  keyboard: AccountKeyboard | undefined,
): PersonalStatusController {
  const layouts = useSystemValue(keyboardLayouts);
  const battery = useSystemValue(power.battery);
  const connection = useSystemValue(network.connection);
  return {
    layout: keyboard && layouts.kind === "value" ? layoutName(layouts.value, keyboard) : undefined,
    battery: battery.kind === "value" ? battery.value : undefined,
    connection: connection.kind === "value" ? connection.value : undefined,
  };
});
