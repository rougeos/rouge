// The emoji picker's search field (T616): it has the keyboard from the moment the picker opens,
// and gives the picker the keys that move in the grid and insert (PICKER_KEYS) before its own
// editing; everything else is typing. The library's search field is a toolbar control whose
// Escape only clears, so this one is the prototype's own, as the launcher's is.
import { useLayoutEffect, useRef, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { Icon, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";

//
// Constants.
//

/** The keys the field gives to the picker: the arrows and pages move the selection, Return
 *  inserts, Option-Return shows the selected emoji's tones, Escape closes what is open. Tab is
 *  not taken: it moves to the categories and the tone, as in any panel. */
export const PICKER_KEYS = ["ArrowDown", "ArrowUp", "ArrowLeft", "ArrowRight", "PageUp", "PageDown", "Enter", "Alt+Enter", "Escape"];

//
// Props.
//

interface EmojiSearchFieldProps {
  readonly value: string;
  readonly label: Text;
  /** Takes the keyboard in the frame it appears in (the picker's, not a canvas picture's). */
  readonly shouldAutoFocus?: boolean;
  readonly testID: string;
  readonly onChangeText: (text: string) => void;
  readonly onKey: (e: KeyDownEvent) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink-0
  h-7
  gap-1.5
  px-2
  rounded-md
  corner-continuous
  bg-fill-2
  text-secondary
`;

const Input = tiwi.input`
  grow
  min-w-0
  bg-transparent
  border-0
  outline-none
  text-sm
  text-primary
  placeholder:text-placeholder
  selection:bg-selection
`;

//
// Component.
//

export const EmojiSearchField: FC<EmojiSearchFieldProps> = props => {
  const { value, label, shouldAutoFocus, testID, onChangeText, onKey } = props;
  const input = useRef<HostNode>(null);
  useLayoutEffect(() => {
    if (shouldAutoFocus && input.current) {
      native.focus(input.current);
    }
  }, []);

  return (
    <Layout role="none">
      <Icon icon={search} size={14} stroke={1.75} />
      <Input
        ref={input}
        role="textbox"
        aria-label={label}
        placeholder={label}
        value={value}
        keys={PICKER_KEYS}
        testID={testID}
        onChangeText={onChangeText}
        onKeyDown={onKey}
      />
    </Layout>
  );
};
