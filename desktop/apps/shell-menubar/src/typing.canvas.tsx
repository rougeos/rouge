// How the person types, on the canvas (T1922): the bar's item with its menu open, in the states of
// design/status-items.md, section 4.6, over fakes of its controllers; a snapshot draws each in light
// and in dark.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { tiwi } from "@rouge-kit/style";
import { TypingStatus } from "./typingStatus.tsx";
import { useAppName } from "./useAppName.ts";
import { useTyping, type TypingMethod, type TypingState } from "./useTyping.ts";

//
// Props.
//

interface CaseProps {
  /** The ways beside the account's own layout. */
  readonly methods: readonly TypingMethod[];
  readonly on: number;
  readonly plain: TypingState["plain"];
}

//
// Style.
//

// The bar's black, with the item at its end, where the menu has its room below.
const Bar = tiwi.view`
  flex
  flex-row
  justify-end
  w-[360px]
  h-7
  px-4
  bg-black
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { methods, on, plain } = props;
  const typing = { methods: [{ layout: "us", name: "English (US)" }, ...methods], on, plain };
  return (
    <Preview>
      <Fakes fakes={[fake(useTyping, () => ({ typing, choose: () => undefined })), fake(useAppName, () => ({ name: "Chess" })), fake(useSettingsRow, () => ({ isOffered: true, open: () => undefined }))]}>
        <Bar role="none">
          <TypingStatus isMenuInitiallyOpen />
        </Bar>
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const KOREAN = { typing: "korean" };

const OPTIONS = { group: "Desktop/Typing", size: [420, 260] as [number, number], padding: 24, background: "sunken" as const };

export const Layout = entry("The account's layout", () => <Case methods={[KOREAN]} on={0} plain={undefined} />, OPTIONS);

export const Korean = entry("Korean", () => <Case methods={[KOREAN]} on={1} plain={undefined} />, OPTIONS);

export const Pinyin = entry("Pinyin, beside Korean", () => <Case methods={[KOREAN, { typing: "pinyin" }]} on={2} plain={undefined} />, OPTIONS);

export const NotInThisApp = entry("Korean, in an app that takes none", () => <Case methods={[KOREAN]} on={1} plain="app" />, OPTIONS);

export const SeveralLayouts = entry("Two layouts of one code", () => (
  <Case methods={[{ layout: "us", variant: "dvorak", name: "English (Dvorak)" }, { layout: "fr", name: "French" }, KOREAN]} on={1} plain={undefined} />
), OPTIONS);
