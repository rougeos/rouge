// A message field to try the emoji picker in (T616), standing for any app's text field: type in
// it, press Control-Command-Space (or the face button) and the picker opens at the caret; an
// emoji chosen goes into the field and the keyboard goes back to it.
//
// What stands in for the system here: the caret's place is the end of the text, found by a
// copy of the text laid out under the field (a field cannot yet tell where its caret is, and in
// the system the app tells the compositor), and the emoji is added at the end.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { native, type HostNode } from "@rouge-kit/react";
import { faceSlightlySmiling } from "@rouge-kit/icons";
import { Column, IconButton, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { EmojiPicker, type ToneChoice } from "./emojiPicker.tsx";
import type { Density } from "./emojiGrid.tsx";

//
// Constants.
//

/** The key that opens the picker, as on a Mac. */
const OPEN_KEYS = ["Ctrl+Mod+Space"];

//
// Props.
//

interface MessageComposerProps {
  readonly defaultText: string;
  readonly density: Density;
  readonly toneChoice: ToneChoice;
  readonly afterInsert: "close" | "stay";
  readonly shouldDrawGlyphs: boolean;
  /** Opens with the picker shown (a picture of it). */
  readonly isInitiallyOpen?: boolean;
  /** The picker holds the keyboard while open (not in a picture: emojiPicker.tsx). */
  readonly isModal?: boolean;
  /** Where the picker opens: under the field, or above it when the field is near the foot. */
  readonly pickerSide?: "bottom" | "top";
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-2
  w-full
`;

const Field = tiwi(Row)`
  relative
  items-center
  grow
  min-w-0
  h-8
  rounded-full
  border-hairline
  border-line-2
  bg-surface-1
  dark:bg-surface-2
`;

// The copy of the text whose end is the caret: under the field, the same size and inset.
const Mirror = tiwi(Row)`
  absolute
  top-0
  bottom-0
  start-0
  items-center
  px-3
  opacity-0
`;

const MirrorText = tiwi.text`
  text-sm
`;

// The caret's place, as tall as the field, so that the picker opens under the field's line.
const Caret = tiwi.view`
  w-0
  h-8
`;

const Input = tiwi.input`
  grow
  min-w-0
  px-3
  bg-transparent
  border-0
  outline-none
  text-sm
  text-primary
  placeholder:text-placeholder
  selection:bg-selection
`;

const Wrap = tiwi(Column)`
  w-full
`;

//
// Component.
//

export const MessageComposer: FC<MessageComposerProps> = props => {
  const { defaultText, density, toneChoice, afterInsert, shouldDrawGlyphs, isInitiallyOpen, isModal, pickerSide, testID } = props;
  const [text, setText] = useState(defaultText);
  const [isOpen, setOpen] = useState(isInitiallyOpen ?? false);
  const input = useRef<HostNode>(null);
  const wasOpen = useRef(isOpen);
  const caret = `${testID}-caret`;

  // When the picker closes, the keyboard goes back to the field, however it was opened.
  useLayoutEffect(() => {
    if (wasOpen.current && !isOpen && input.current) {
      native.focus(input.current);
    }
    wasOpen.current = isOpen;
  }, [isOpen]);

  return (
    <Wrap role="none">
      <Layout role="none">
        <Field role="none">
          <Mirror role="none">
            <MirrorText>{text}</MirrorText>
            <Caret id={caret} role="none" />
          </Mirror>
          <Input
            ref={input}
            role="textbox"
            aria-label={t`Message`}
            placeholder={t`Message`}
            value={text}
            keys={OPEN_KEYS}
            testID={`${testID}-field`}
            onChangeText={setText}
            onKeyDown={() => setOpen(true)}
          />
        </Field>
        <IconButton label={t`Emoji & Symbols`} icon={faceSlightlySmiling} isBare testID={`${testID}-emoji`} onPress={() => setOpen(true)} />
      </Layout>
      {isOpen ? (
        <EmojiPicker
          density={density}
          toneChoice={toneChoice}
          categoryPlace="bottom"
          afterInsert={afterInsert}
          shouldDrawGlyphs={shouldDrawGlyphs}
          shouldAutoFocus
          anchor={caret}
          side={pickerSide}
          isModal={isModal}
          testID={`${testID}-picker`}
          onInsert={(emoji) => setText((was) => was + emoji)}
          onClose={() => setOpen(false)}
        />
      ) : null}
    </Wrap>
  );
};
