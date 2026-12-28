// One of what is paused, in the question when memory runs out (memoryQuestionDialog.tsx): which it
// is, its windows, the memory it holds, and the button that ends it.
import type { FC } from "react";
import { AppIcon, Button, Icon, Row, SectionRow } from "@rouge-kit/components";
import { container } from "@rouge-kit/icons";
import { formatSize, plural, t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface PausedApp {
  readonly id: string;
  readonly name: Text;
  /** Undefined for one with no icon. */
  readonly icon: AppIconFile | undefined;
  readonly isEnvironment: boolean;
  readonly windowCount: number;
  readonly bytes: number;
  /** It was told to end, and is not gone yet. */
  readonly isEnding: boolean;
}

//
// Props.
//

interface PausedAppRowProps {
  readonly app: PausedApp;
  readonly onEnd: (id: string) => void;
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

  return (
    <SectionRow
      label={name}
      detail={windowCount > 0 ? t`${plural(windowCount, { one: "# window", other: "# windows" })}` : t`In the background`}
      value={isEnding ? t`Quitting…` : formatSize(bytes)}
      isAlignedNumber
      picture={isEnvironment ? <Glyph role="none"><Icon icon={container} size={20} /></Glyph> : <AppIcon icon={icon} size={28} />}
      testID={`memory-app-${id}`}
    >
      <Button label={t`Force Quit ${name}`} isDisabled={isEnding} testID={`memory-end-${id}`} onPress={() => onEnd(id)}>{t`Force Quit`}</Button>
    </SectionRow>
  );
};
