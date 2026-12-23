// The name of the app in front, in the bar, while the app does not answer (T662): it says so, and a
// press on it offers Force Quit. An app that answers keeps its name as it is, which takes no press.
//
// Two looks for the design round. `words`: the state in words beside the name. `mark`: a mark
// beside the name, and the words in its menu.
import type { FC } from "react";
import { triangleAlert } from "@rouge-kit/icons";
import { Icon, Menu, Pressable, Text } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { appSays } from "./app-states.ts";

//
// Types.
//

export type StuckNameLook = "words" | "mark";

//
// Props.
//

interface StuckAppNameProps {
  readonly name: string;
  readonly look: StuckNameLook;
  /** Previews only: its menu is open. */
  readonly isInitiallyOpen: boolean;
  readonly testID: string;
  readonly onForceQuit: () => void;
}

//
// Style.
//

// As a menu's title on the black bar, in the place of the app's name.
const NameBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  shrink-0
  h-6
  px-2
  gap-1.5
  rounded-md
  corner-continuous
  text-white/90
  active:bg-white/12
  open:bg-white/12
`;

const State = tiwi.text`
  text-white/60
`;

//
// Component.
//

export const StuckAppName: FC<StuckAppNameProps> = props => {
  const { name, look, isInitiallyOpen, testID, onForceQuit } = props;
  const says = appSays(name, "stuck");

  return (
    <Menu
      label={says}
      entries={[
        ...(look === "mark" ? [{ group: says }] : []),
        { value: "quit", label: t`Force Quit`, isDestructive: true },
      ]}
      isInitiallyOpen={isInitiallyOpen}
      testID={testID}
      trigger={
        <NameBox label={says}>
          <Text $weight="semibold" $tone="inherit">{name}</Text>
          {look === "words" ? <State><Tr>Not Answering</Tr></State> : <Icon icon={triangleAlert} size={14} stroke={2} />}
        </NameBox>
      }
      onAction={onForceQuit}
    />
  );
};
