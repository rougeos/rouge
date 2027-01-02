import type { FC } from "react";
import { Button, Column } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface CommandsNoteProps {
  readonly kind: "needed" | "optional";
  readonly isInstalled: boolean;
  readonly isModeOn: boolean;
  readonly isAdministrator: boolean;
  readonly isLinked: boolean;
  readonly onOpenSettings: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-controls
  w-full
`;

const Sentence = tiwi.text`
  text-[14px]
  leading-5
  text-primary
  whitespace-normal
`;

//
// Component.
//

/** What an app's page says when the app asks to run commands on the computer (D585). */
export const CommandsNote: FC<CommandsNoteProps> = props => {
  const { kind, isInstalled, isModeOn, isAdministrator, isLinked, onOpenSettings } = props;
  const sentence = kind === "optional"
    ? t`Some features of this app may not work, because it can’t run commands on your computer.`
    : !isModeOn
      ? isInstalled
        ? isAdministrator
          ? t`This app needs to run commands, so it can’t open until you turn on Developer Mode in Settings.`
          : t`This app needs to run commands, so it can’t open until an administrator turns on Developer Mode in Settings.`
        : isAdministrator
          ? t`This app needs to run commands, so you can install it only with Developer Mode on.`
          : t`This app needs to run commands, so it can be installed only after an administrator turns on Developer Mode in Settings.`
      : !isInstalled
        ? t`This app needs to run commands, so you’ll be asked to link it to an environment when you first open it.`
        : isLinked ? undefined
        : t`When you open this app, you’ll be asked to link it to an environment. It can’t run without one.`;

  if (!sentence) {
    return undefined;
  }

  return (
    <Layout>
      <Sentence role="status">{sentence}</Sentence>
      {kind === "needed" && !isModeOn && isAdministrator && <Button onPress={onOpenSettings}><Tr>Open Settings</Tr></Button>}
    </Layout>
  );
};
