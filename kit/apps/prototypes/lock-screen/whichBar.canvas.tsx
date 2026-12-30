// The bars that the lock screen's controls have had, numbered, for the owner to say which one was agreed
// (T2743): today's, the one that the design round ended with on 2026-12-23 (T310), and the three of the
// later comparison (T2595). Each over the same still gold, in light and in dark.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { batteryMedium, personArmsSpread, power, wifi } from "@rouge-kit/icons";
import { BarLook, GoldBackground, LockBar, type BarLookKind, type LockBarItem } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { BarPeople } from "./barPeople.tsx";
import { strings } from "./strings.ts";
import { usersOf } from "./users.ts";

//
// Constants.
//

const W = 1280;
const H = 800;
const noop = () => undefined;

const BATTERY: LockBarItem = { kind: "status", testID: "battery", label: strings.battery, icon: batteryMedium, text: "82%" };
const WIFI: LockBarItem = { kind: "menu", testID: "wifi", label: strings.wifi, trigger: wifi, entries: [], onAction: noop };
const AIDS: LockBarItem = { kind: "menu", testID: "aids", label: strings.accessibility, trigger: personArmsSpread, entries: [], onAction: noop };
const LAYOUT: LockBarItem = { kind: "menu", testID: "layout", label: strings.keyboardLayout, trigger: "U.S.", entries: [], onAction: noop };
const POWER: LockBarItem = { kind: "menu", testID: "power", label: strings.power, trigger: power, entries: [], onAction: noop };
const ALL = [BATTERY, WIFI, AIDS, LAYOUT, POWER];

interface Way {
  readonly name: string;
  readonly look: BarLookKind;
  readonly items: readonly LockBarItem[];
  readonly hasPeople?: boolean;
}

const WAYS: readonly Way[] = [
  { name: "1  Today, on the laptop", look: "today", items: [BATTERY, WIFI, POWER] },
  { name: "2  December 23, one person", look: "approved", items: ALL },
  { name: "3  December 23, several people", look: "approved", items: ALL, hasPeople: true },
  { name: "4  Setup's soft controls", look: "clear", items: ALL },
  { name: "5  Dark smoke", look: "smoke", items: ALL },
  { name: "6  Softer shape", look: "plain", items: ALL },
];

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const Sheet = tiwi(Column)`
  absolute
  inset-0
  justify-center
  gap-10
  px-12
`;

const Line = tiwi(Row)`
  items-center
  gap-6
`;

const Name = tiwi.text`
  w-72
  text-lg
  font-medium
  text-white
`;

const Cell = tiwi.view`
  relative
  w-[420px]
  h-8
`;

//
// Component.
//

const WhichBar: FC = () => (
  <Preview>
    <Screen role="none" style={{ w: W, h: H }}>
      <GoldBackground w={W} h={H} color={usersOf(1)[0]!.color} speed={0} density="medium" isFrozen veil={0.3} />
      <Sheet role="none">
        <Line role="none">
          <Name role="none">{""}</Name>
          {["Light", "Dark"].map(title => <Cell key={title} role="none"><Name role="none">{title}</Name></Cell>)}
        </Line>
        {WAYS.map(({ name, look, items, hasPeople }) => (
          <Line key={name} role="none">
            <Name role="none">{name}</Name>
            {(["light", "dark"] as const).map(appearance => (
              <Cell key={appearance} role="none" appearance={appearance}>
                <BarLook.Provider value={{ kind: look, isOpaque: false, people: hasPeople ? <BarPeople users={usersOf(3)} chosen={0} onChoose={noop} /> : undefined }}>
                  <LockBar label={strings.controls} testID={`bar-${appearance}`} inset={0} items={items} />
                </BarLook.Provider>
              </Cell>
            ))}
          </Line>
        ))}
      </Sheet>
    </Screen>
  </Preview>
);

//
// Entries.
//

export const Which = entry("Lock screen controls: which bar?", () => <WhichBar />, { group: "Prototypes/Desktop", size: [W, H], padding: 0 });
