// The sign that the microphone is in use (D87), first of the bar's status, so that no app's icon moves it
// and no lack of room takes it out: orange while a program records, and gray while that is not known. Its
// menu names who it is, one row each, and a press on an app's row brings the app to the front.
import { useState, type FC } from "react";
import { Icon, Menu, Pressable, type MenuEntry } from "@rouge-kit/components";
import { mic } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useRecording } from "./useRecording.ts";

//
// Props.
//

interface RecordingStatusProps {
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
}

//
// Style.
//

const ItemBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  px-1
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12
`;

const Sign = tiwi.view`
  flex
  items-center
  justify-center
  w-6
  h-4
  rounded-full

  ${{
    state: {
      recording: `bg-orange-500`,
      notKnown: `bg-white/28`,
    },
  }}
`;

const Glyph = tiwi(Icon)`
  w-3
  h-3
  text-white/90
`;

// Read by assistive technology alone: a status is announced as it is added, so each new one is said.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

//
// Component.
//

export const RecordingStatus: FC<RecordingStatusProps> = props => {
  const { isMenuInitiallyOpen } = props;
  const { state, recorders, spoken } = useRecording();
  const [isMenuOpen, setIsMenuOpen] = useState(!!isMenuInitiallyOpen);
  if (state === "quiet") {
    return undefined;
  }
  const label = state === "recording" ? t`Microphone in use` : t`Microphone use not known`;
  const entries: MenuEntry[] = state === "recording"
    ? [
        { group: t.string`Using the microphone` },
        ...recorders.map(({ key, label: name, app }) => ({ value: key, label: name, app })),
      ]
    : [{ value: "notKnown", label: t`Your computer cannot tell whether the microphone is in use`, isDisabled: true, isWarning: true }];

  return (
    <>
      {spoken ? <Said key={spoken.count} role="status" aria-label={spoken.text} /> : undefined}
      <Menu
        label={label}
        entries={entries}
        align="end"
        isInitiallyOpen={isMenuOpen}
        testID="menu-bar-recording"
        trigger={
          <ItemBox label={label} testID="menu-bar-recording-item">
            <Sign role="none" $state={state} testID={`menu-bar-recording-${state}`}>
              <Glyph icon={mic} />
            </Sign>
          </ItemBox>
        }
        onAction={(value) => recorders.find((one) => one.key === value)?.open?.()}
        onOpenChange={setIsMenuOpen}
      />
    </>
  );
};
