// The launcher's field: a magnifier and a large text input with no border, which is the top of the
// panel and not a control in it. It has the focus from the start, and nothing else in the panel ever
// takes it. The keys in `keys` go to the panel before the field's own editing. At its end is the way
// between the apps and the list of shortcuts (T741), a button that leaves the field its focus.
import { useLayoutEffect, useRef, type FC } from "react";
import { Icon, Pressable, Row } from "@rouge-kit/components";
import { keyboard, layoutGrid, search } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface LauncherFieldProps {
  readonly text: string;
  readonly placeholder: Text;
  readonly keys: string[];
  /** The test id of the selected row, which a screen reader follows. */
  readonly activeID: string | undefined;
  /** What the panel lists now. */
  readonly view: "apps" | "shortcuts";
  readonly testID: string;
  readonly onChangeText: (text: string) => void;
  readonly onKey: (e: KeyDownEvent) => void;
  /** Goes to the other of the two. Undefined where there is only one, and then there is no button. */
  readonly onSwitch: (() => void) | undefined;
}

//
// Style.
//

// The buttons' own room stands as far from the edge as the magnifier: 12 pt and the button's 4.
const Layout = tiwi(Row)`
  items-center
  shrink-0
  h-14
  gap-3
  ps-4
  pe-3
  text-secondary
`;

const Input = tiwi.input`
  grow
  min-w-0
  bg-transparent
  border-0
  outline-none
  text-[22px]
  leading-[26px]
  text-primary
  placeholder:text-placeholder
  selection:bg-selection
`;

const Switch = tiwi(Pressable)`
  flex
  flex-row
  items-center
  justify-center
  shrink-0
  size-8
  rounded-lg
  corner-continuous
  bg-fill-2
  text-secondary
  active:bg-fill-4
`;

//
// Component.
//

export const LauncherField: FC<LauncherFieldProps> = props => {
  const { text, placeholder, keys, activeID, view, testID, onChangeText, onKey, onSwitch } = props;

  // The panel that the button turns into mounts its field as the other one goes, which still has
  // the focus then: `autoFocus` leaves it where it is, so the field asks for it outright.
  const input = useRef<HostNode>(null);
  useLayoutEffect(() => {
    if (input.current) {
      native.focus(input.current);
    }
  }, []);

  return (
    <Layout role="none">
      <Icon icon={search} size={22} stroke={1.75} />
      <Input
        ref={input}
        autoFocus
        role="textbox"
        aria-label={placeholder}
        aria-activedescendant={activeID}
        placeholder={placeholder}
        value={text}
        keys={keys}
        testID={testID}
        onChangeText={onChangeText}
        onKeyDown={onKey}
      />
      {onSwitch ? (
        <Switch label={view === "apps" ? t`Shortcuts` : t`Apps`} isFocusable={false} testID={`${testID}-switch`} onPress={onSwitch}>
          <Icon icon={view === "apps" ? keyboard : layoutGrid} size={18} stroke={1.75} />
        </Switch>
      ) : null}
    </Layout>
  );
};
