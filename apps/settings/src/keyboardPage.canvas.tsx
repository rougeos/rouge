// Settings' page for the keyboards (T1922), for its design round. Every entry can be used: the list, the menus
// and the learned words answer from a sample, and nothing of this computer is read or changed.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AddedMethod, KeyboardLayout } from "@rouge-kit/system";
import { KeyboardPage, type KeyboardPageProps } from "./keyboardPage.tsx";
import { useKeyboard, type Forgetting, type KeyboardController } from "./useKeyboard.ts";
import { useKeyboardLayouts } from "./useKeyboardLayouts.ts";

//
// Constants.
//

// Some of the system's.
const LAYOUTS: readonly KeyboardLayout[] = [
  ["us", "", "English (US)"], ["us", "dvorak", "English (Dvorak)"], ["us", "intl", "English (US, intl., with dead keys)"], ["gb", "", "English (UK)"],
  ["fr", "", "French"], ["fr", "bepo", "French (BEPO)"], ["ca", "", "French (Canada)"], ["ch", "fr", "French (Switzerland)"], ["ch", "", "German (Switzerland)"],
  ["de", "", "German"], ["at", "", "German (Austria)"], ["gr", "", "Greek"], ["it", "", "Italian"], ["no", "", "Norwegian"], ["pl", "", "Polish"],
  ["pt", "", "Portuguese"], ["br", "", "Portuguese (Brazil)"], ["ru", "", "Russian"], ["ru", "phonetic", "Russian (phonetic)"], ["es", "", "Spanish"], ["ua", "", "Ukrainian"],
].map(([layout, variant, name]) => ({ layout, variant, name, englishName: name }));

//
// Functions.
//

interface Sample {
  readonly methods: readonly AddedMethod[];
  readonly forgetting?: Forgetting;
  readonly refusal?: KeyboardController["refusal"];
  readonly isUnavailable?: boolean;
}

function useSampleKeyboard(sample: Sample): KeyboardController {
  const [methods, setMethods] = useState(sample.methods);
  const [forgetting, setForgetting] = useState<Forgetting>(sample.forgetting ?? "none");
  const [hasFirst, setHasFirst] = useState(false);

  if (sample.isUnavailable) {
    return { value: { kind: "noService" }, refusal: undefined, forgetting, hasFirst, changes: undefined };
  }
  return {
    value: { kind: "value", value: { shortcutKey: undefined, methods, isForgettingWords: forgetting === "pending" } },
    refusal: sample.refusal,
    forgetting,
    hasFirst,
    changes: {
      onAdd: method => {
        setHasFirst(hasFirst || "typing" in method && !methods.some(other => "typing" in other));
        setMethods([...methods, method]);
      },
      onMove: (method, by) => {
        const from = methods.indexOf(method);
        setMethods(methods.toSpliced(from, 1).toSpliced(from + by, 0, method));
      },
      onRemove: method => setMethods(methods.filter(other => other !== method)),
      onForget: () => {
        setForgetting("pending");
        setTimeout(() => setForgetting("done"), 1200);
      },
    },
  };
}

//
// Props.
//

interface CaseProps extends KeyboardPageProps {
  readonly sample: Sample;
  /** The list of layouts is not read yet. */
  readonly hasNoLayouts?: boolean;
}

//
// Style.
//

// As wide as Settings' own page, with its gaps. A dialog is drawn over it.
const Page = tiwi(Column)`
  relative
  gap-section
  w-[620px]
  h-[520px]
  px-6
  pt-2
  pb-8
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { sample, hasNoLayouts, initialMenu, isInitiallyAsking, initialSearch } = props;
  return (
    <Preview>
      <Fakes fakes={[
        fake(useKeyboard, () => useSampleKeyboard(sample)),
        fake(useKeyboardLayouts, () => ({ own: { layout: "us", variant: "" }, layouts: hasNoLayouts ? undefined : LAYOUTS })),
      ]}>
        <Page role="none">
          <KeyboardPage initialMenu={initialMenu} isInitiallyAsking={isInitiallyAsking} initialSearch={initialSearch} />
        </Page>
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Apps/Settings", size: [668, 568] as [number, number], padding: 24 };
const BOTH = { methods: [{ typing: "korean" }, { typing: "pinyin" }] };
const SEVERAL = { methods: [{ layout: "ru" }, { typing: "korean" }, { layout: "ch", variant: "fr" }, { layout: "zz" }] };

export const Both = entry("Keyboard: Korean and Pinyin", () => <Case sample={BOTH} />, OPTIONS);

export const One = entry("Keyboard: the account's own alone", () => <Case sample={{ methods: [] }} hasNoLayouts />, OPTIONS);

export const Adding = entry("Keyboard: adding one", () => <Case sample={{ methods: [] }} initialMenu="add" />, OPTIONS);

export const Several = entry("Keyboard: several layouts", () => <Case sample={SEVERAL} />, OPTIONS);

export const AddingLayout = entry("Keyboard: adding a layout", () => <Case sample={BOTH} initialSearch="" />, OPTIONS);

export const FindingLayout = entry("Keyboard: finding a layout", () => <Case sample={SEVERAL} initialSearch="swi" />, OPTIONS);

export const RowMenu = entry("Keyboard: a row's menu", () => <Case sample={BOTH} initialMenu="pinyin" />, OPTIONS);

export const Asking = entry("Keyboard: forgetting, the question", () => <Case sample={BOTH} isInitiallyAsking />, OPTIONS);

export const BeingForgotten = entry("Keyboard: forgetting", () => <Case sample={{ ...BOTH, forgetting: "pending" }} />, OPTIONS);

export const NotConfirmed = entry("Keyboard: forgetting, not confirmed", () => <Case sample={{ ...BOTH, forgetting: "late" }} />, OPTIONS);

export const NotSaved = entry("Keyboard: a change that was not saved", () => <Case sample={{ ...BOTH, refusal: { kind: "unavailable" } }} />, OPTIONS);

export const Unavailable = entry("Keyboard: no settings service", () => <Case sample={{ methods: [], isUnavailable: true }} />, OPTIONS);
