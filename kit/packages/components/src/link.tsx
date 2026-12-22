// A link inside a sentence (kit/design/components.md, section 16): a pressable run of the text
// around it, which it wraps and truncates with (kit/docs/proposals/inline-text.md). Primary ink,
// underlined; no change under the pointer (D63); the secondary ink while pressed; the focus
// ring from the keyboard only, around each line of its words.
//
//   <Hint>Press Return to save, or <Link onPress={openHelp}>read the help</Link>.</Hint>
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { usePressable } from "./usePressable.ts";
import type { ForcedState } from "./preview.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

interface LinkProps {
  readonly children: ReactNode;
  readonly isDisabled?: boolean;
  /** Its accessible name, when its words are not enough. */
  readonly label?: Text;
  readonly testID?: string;
  /** Inside a <Preview>: draw it pressed or focused from the keyboard. */
  readonly forceState?: readonly ForcedState[];
  readonly onPress: () => void;
}

//
// Style.
//

const Run = tiwi.text`
  text-primary
  underline
  active:text-secondary
  focus-visible:ring-2
  ring-focus-ring

  ${{
    disabled: `text-tertiary`,
  }}
`;

//
// Component.
//

export const Link: FC<LinkProps> = props => {
  const { children, isDisabled, label, testID, forceState, onPress } = props;
  // By name, not spread: a run of text is focusable as a link already, and takes no default or
  // cancel action.
  const host = usePressable({ isDisabled, label, testID, forceState, role: "link", onPress });

  return (
    <Run
      $disabled={isDisabled}
      testID={host.testID}
      role={host.role}
      aria-label={host["aria-label"]}
      aria-expanded={host["aria-expanded"]}
      aria-haspopup={host["aria-haspopup"]}
      disabled={host.disabled}
      forceState={host.forceState}
      onPress={host.onPress}
      onTrack={host.onTrack}
    >
      {children}
    </Run>
  );
};
