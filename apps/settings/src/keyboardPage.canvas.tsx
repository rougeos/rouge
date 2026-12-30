// Settings' page for the keyboards with the choice for a held letter (T2699). The page answers from a
// sample, and nothing of this computer is read or changed.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Accounts, AddedMethod, keyboard } from "@rouge-kit/system";
import { KeyboardPage } from "./keyboardPage.tsx";
import { useHeldLetter, type HeldLetter } from "./useHeldLetter.ts";
import { useKeyboard, type KeyboardController } from "./useKeyboard.ts";
import { useKeyboardLayouts } from "./useKeyboardLayouts.ts";

//
// Props.
//

interface CaseProps {
  readonly methods: readonly AddedMethod[];
}

//
// Style.
//

// As wide as Settings' own page, with its gaps.
const Page = tiwi(Column)`
  relative
  gap-section
  w-[620px]
  h-[540px]
  px-6
  pt-2
  pb-8
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { methods } = props;
  const [held, setHeld] = useState<HeldLetter>("accents");
  const sample: KeyboardController = {
    value: { kind: "value", value: { shortcutKey: undefined, methods, isForgettingWords: false } },
    refusal: undefined,
    forgetRefusal: undefined,
    forgetting: "none",
    hasFirst: false,
    changes: { onAdd: () => undefined, onMove: () => undefined, onRemove: () => undefined, onAskForget: undefined },
    onCancelForget: () => undefined,
    onConfirmForget: undefined,
  };

  return (
    <Preview>
      <Fakes fakes={[
        fake(useKeyboard, () => sample),
        fake(useKeyboardLayouts, () => ({ own: { layout: "us", variant: "" }, layouts: [{ layout: "us", variant: "", name: "English (US)", englishName: "English (US)" }], available: [] })),
        fake(useHeldLetter, () => ({ value: held, onChange: setHeld })),
      ]}>
        <Page role="none">
          <KeyboardPage accounts={{} as Accounts} keyboardSettings={{} as typeof keyboard.settings} />
        </Page>
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Apps/Settings", size: [668, 590] as [number, number], padding: 24 };

export const HeldLetterAlone = entry("Keyboard: hold a letter", () => <Case methods={[]} />, OPTIONS);
