// The two lines of a settings row: today's and three candidates, on the same rows and on real
// Settings pages (T2823). All names and figures are made up; the setup's words are those of its
// Privacy page (T497). The canvas's own switches give light, dark and the zoom.
import type { FC, ReactNode } from "react";
import { entry, useKnobs } from "@rouge-kit/canvas";
import { Column, Row, Section, SectionRow, Select, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Accounts } from "@rouge-kit/system";
import type { Bluetooth } from "@rouge-kit/system/bluetooth";
import { SectionRowLookContext, type SectionRowLook } from "../../../packages/components/src/section-row-look.ts";
import { AreaTile } from "../../../../apps/settings/src/areaTile.tsx";
import { BluetoothPage } from "../../../../apps/settings/src/bluetoothPage.tsx";
import { KeyboardPage } from "../../../../apps/settings/src/keyboardPage.tsx";
import { useBluetoothPage } from "../../../../apps/settings/src/useBluetoothPage.ts";
import { useKeyboard } from "../../../../apps/settings/src/useKeyboard.ts";
import { useKeyboardLayouts } from "../../../../apps/settings/src/useKeyboardLayouts.ts";

//
// Constants.
//

const CANDIDATES: readonly { readonly lines: SectionRowLook["lines"]; readonly title: string; readonly values: string }[] = [
  { lines: "today", title: "Today", values: "13/16 and 12/16, nothing between, a two-line row 44 high" },
  { lines: "smaller", title: "A · Smaller second line", values: "13/16 and 11/14, 2 between, 2 above and below, row 48" },
  { lines: "weight", title: "B · Heavier first line", values: "13/16 medium and 12/15, 2 between, 2 above and below, row 49" },
  { lines: "air", title: "C · More air", values: "13/16 and 12/15, 2 between, 4 above and below, row 53" },
];

const nothing = () => {};

const FAKES = [
  fake(useKeyboard, () => ({
    value: { kind: "value", value: { methods: [{ typing: "pinyin" }, { typing: "korean" }], isForgettingWords: false, shortcutKey: "control" } },
    refusal: undefined, forgetRefusal: undefined, forgetting: "none", hasFirst: false,
    changes: { onAdd: nothing, onMove: nothing, onRemove: nothing, onAskForget: nothing },
    onCancelForget: nothing, onConfirmForget: undefined,
  })),
  fake(useKeyboardLayouts, () => ({ own: { layout: "us", variant: "" }, layouts: [], available: [] })),
  fake(useBluetoothPage, () => ({
    value: {
      kind: "value",
      value: {
        power: "onForKeyboard", offLeavesNoKeyboard: false, offLeavesNoPointer: false,
        devices: [
          { device: "1", name: { text: "Desk Keyboard" }, link: "connected", may: ["disconnect"], battery: 82, hasFailed: false, isLastKeyboard: false, isLastPointer: false },
          { device: "2", name: { text: "Travel Mouse" }, link: "notConnected", may: ["connect"], hasFailed: false, isLastKeyboard: false, isLastPointer: false },
        ],
      },
    } as never,
    isOn: true, pending: undefined, failure: undefined, warning: undefined,
    onPower: nothing, onDevice: nothing, onConfirm: nothing, onCancel: nothing,
  })),
];

//
// Props.
//

interface CompareProps {
  readonly width: number;
  readonly children: ReactNode;
}

//
// Style.
//

const Sheet = tiwi(Row)`
  flex-wrap
  items-start
  gap-8

  ${{
    rows: "w-[912px]",
    pages: "w-[992px]",
  }}
`;

const Cell = tiwi(Column)`
  gap-3
`;

const Name = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Values = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const Compare: FC<CompareProps> = props => {
  const { width, children } = props;
  const k = useKnobs({ isLargerText: false });
  return (
    <>
      {CANDIDATES.map(({ lines, title, values }) => (
        <Cell key={lines} role="group" aria-label={title} style={{ w: width }}>
          <Column role="none">
            <Name role="heading">{title}</Name>
            <Values>{values}</Values>
          </Column>
          <SectionRowLookContext.Provider value={{ lines, isLargerText: k.isLargerText }}>
            {children}
          </SectionRowLookContext.Provider>
        </Cell>
      ))}
    </>
  );
};

const Samples: FC = () => (
  <>
    <Section>
      <SectionRow label={t`Location services`} isLabelOfControl
        detail={t`The Rouge location service receives your IP address and nearby Wi-Fi identifiers. Only apps you allow get your approximate location.`}>
        <Switch label={t`Location services`} isChecked onChange={nothing} />
      </SectionRow>
      <SectionRow label={t`Share usage data`} isLabelOfControl detail={t`Help the Rouge team understand which features people use.`}>
        <Switch label={t`Share usage data`} isChecked={false} onChange={nothing} />
      </SectionRow>
      <SectionRow label={t`Send error reports`} isLabelOfControl detail={t`Help the Rouge team find and fix errors.`}>
        <Switch label={t`Send error reports`} isChecked onChange={nothing} />
      </SectionRow>
      <SectionRow label={t`City or town`} value={t`Lisbon`} />
      <SectionRow label={t`Location for weather`} isLabelOfControl detail={t`Used when you are offline.`}>
        <Select label={t`Location for weather`} options={[{ value: "city", label: t`City or town` }]} value="city" onChange={nothing} />
      </SectionRow>
    </Section>
    <Section note={t`A note under a panel is 12 points today, in every candidate.`}>
      <SectionRow label={t`Home network`} detail={t`Connected`} picture={<AreaTile area="wifi" hasNoBattery={false} isLarge />}
        value={t`Strong`} />
      <SectionRow label={t`Keep your files, photos and settings the same on every computer you use`} isLabelOfControl
        detail={t`Changes go to your own server while this computer is plugged in and on a network you have said is yours. Large files wait until the night, and nothing is removed from this computer until the server has said that it holds a copy.`}>
        <Switch label={t`Keep your files, photos and settings the same on every computer you use`} isChecked onChange={nothing} />
      </SectionRow>
      <SectionRow label={t`App permissions`} detail={t`What each app may use.`} onPress={nothing} />
      <SectionRow label={t`Backup`} detail={t`The last one did not finish.`} isWarning onPress={nothing} />
    </Section>
  </>
);

//
// Entries.
//

const STAGE = { group: "Prototypes/Settings rows", size: "content" } as const;

export const TwoLines = entry("Settings rows, two lines", () => (
  <Sheet role="none" $rows>
    <Compare width={440}><Samples /></Compare>
  </Sheet>
), STAGE);

export const Pages = entry("Settings rows, two lines: real pages", () => (
  <Fakes fakes={FAKES}>
    <Sheet role="none" $pages>
      <Compare width={480}>
        <Column role="group" aria-label="Keyboard" className="gap-section">
          <KeyboardPage accounts={{} as Accounts} keyboardSettings={{} as never} />
        </Column>
        <Column role="group" aria-label="Bluetooth" className="gap-section">
          <BluetoothPage bluetooth={{} as Bluetooth} />
        </Column>
      </Compare>
    </Sheet>
  </Fakes>
), STAGE);
