// The Dark Mode tile: a press turns it on or off for every app.
import type { FC, Ref } from "react";
import type { HostNode } from "@rouge-kit/react";
import { contrast } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { QuickTile } from "./quickTile.tsx";
import { useDarkMode } from "./useDarkMode.ts";

//
// Props.
//

interface DarkModeTileProps {
  readonly toggleRef: Ref<HostNode>;
  readonly testID: string;
}

//
// Component.
//

export const DarkModeTile: FC<DarkModeTileProps> = props => {
  const { toggleRef, testID } = props;
  const { isDark, setDark } = useDarkMode();
  if (isDark === undefined) {
    return null;
  }

  return (
    <QuickTile
      label={t`Dark Mode`}
      status={isDark ? t`On` : t`Off`}
      icon={contrast}
      state={isDark ? "on" : "off"}
      toggleRef={toggleRef}
      isFixedWidth
      testID={testID}
      onToggle={() => setDark(!isDark)}
    />
  );
};
