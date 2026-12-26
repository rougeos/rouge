// The Do Not Disturb tile: while it is on, no banner comes but a critical notice's, and what is held
// back is in the column all the same. It holds after a restart.
import type { FC, Ref } from "react";
import type { HostNode } from "@rouge-kit/react";
import { moon } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { useDoNotDisturb } from "@rouge-kit/shell-notices";
import { QuickTile } from "./quickTile.tsx";

//
// Props.
//

interface DoNotDisturbTileProps {
  readonly toggleRef: Ref<HostNode>;
  readonly testID: string;
}

//
// Component.
//

export const DoNotDisturbTile: FC<DoNotDisturbTileProps> = props => {
  const { toggleRef, testID } = props;
  const { isOn, set } = useDoNotDisturb();

  return (
    <QuickTile
      label={t`Do Not Disturb`}
      status={isOn ? t`On` : t`Off`}
      icon={moon}
      state={isOn ? "on" : "off"}
      toggleRef={toggleRef}
      isFixedWidth
      testID={testID}
      onToggle={() => set(!isOn)}
    />
  );
};
