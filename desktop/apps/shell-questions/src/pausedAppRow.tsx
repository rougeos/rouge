// One of what is paused, in the question when memory runs out (memoryQuestionDialog.tsx): which it
// is, its windows, the memory it holds, and the button that ends it.
import type { FC } from "react";
import { AppIcon, Button, Icon, Row, SectionRow } from "@rouge-kit/components";
import { container } from "@rouge-kit/icons";
import { formatSize, plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { PausedApp } from "./pausedApps.ts";

//
// Props.
//

interface PausedAppRowProps {
  readonly app: PausedApp;
  readonly onEnd: (app: PausedApp) => void;
}

//
// Style.
//

const Glyph = tiwi(Row)`
  size-7
  items-center
  justify-center
  text-secondary
`;

//
// Component.
//

export const PausedAppRow: FC<PausedAppRowProps> = props => {
  const { app, onEnd } = props;
  const { id, name, icon, isEnvironment, windowCount, bytes, isEnding } = app;
  const detail = windowCount > 0 ? t`${plural(windowCount, { one: "# window", other: "# windows" })}` : t`In the background`;
  const value = isEnding ? t`Quitting…` : formatSize(bytes);

  return (
    <SectionRow
      label={name}
      detail={detail}
      value={value}
      isAlignedNumber
      picture={isEnvironment ? <Glyph role="none"><Icon icon={container} size={20} /></Glyph> : <AppIcon icon={icon} size={28} />}
      testID={`memory-app-${id}`}
    >
      <Button label={t`Force Quit ${name}`} description={t`${detail}, ${value}`} isDisabled={isEnding} testID={`memory-end-${id}`} onPress={() => onEnd(app)}>{t`Force Quit`}</Button>
    </SectionRow>
  );
};
