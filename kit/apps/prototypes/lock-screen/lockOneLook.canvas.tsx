// One look for the lock screen's controls and its password field, whatever is behind and whatever the
// appearance (T2743; the owner, 2026-12-30: "a sort of universal look that works on light background and
// dark backgrounds alike, based on a blurred material background like we use for windows"). It starts from
// the clear glass that the owner liked on the field. The first entry is the whole screen over each picture;
// the second the states, close up.
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { arrowBigUpDash, batteryMedium, power, wifi } from "@rouge-kit/icons";
import { GlassLook, LockBar, LockPrompt, LockSubmit, SecretField, type GlassVersion, type LockBarItem, type LockBarKeys } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { SomebodyElse } from "../../../../desktop/apps/lock/src/somebodyElse.tsx";
import { LockLivePicture, PICTURES, type LivePicture } from "./lockLivePicture.tsx";
import { LockOneLookScreen, SCREEN_STATES, type ScreenState } from "./lockOneLookScreen.tsx";
import { strings } from "./strings.ts";

//
// Types.
//

interface Look {
  readonly version: GlassVersion;
  readonly isOpaque: boolean;
  readonly isStrong: boolean;
}

interface BarRow {
  readonly name: string;
  readonly isStrong?: boolean;
  readonly isOpaque?: boolean;
  readonly pressed?: string;
  readonly focused?: string;
  readonly hasOther?: boolean;
}

interface FieldRow {
  readonly name: string;
  readonly isStrong?: boolean;
  readonly isOpaque?: boolean;
  readonly typed: number;
  readonly hasKeys: boolean;
  readonly message?: string;
  readonly isInvalid?: boolean;
  readonly isClosed?: boolean;
  readonly isCapsLock?: boolean;
}

//
// Constants.
//

const GROUP = "Prototypes/Lock screen: one look (T2743)";
const W = 1280;
const H = 800;
const VERSIONS: readonly GlassVersion[] = ["dense", "clear"];
const CELL = { w: 272, h: 60 };
const noop = () => undefined;

const ITEMS: readonly LockBarItem[] = [
  { kind: "status", testID: "battery", label: strings.battery, icon: batteryMedium, text: "82%" },
  { kind: "menu", testID: "wifi", label: strings.wifi, trigger: wifi, entries: [], onAction: noop },
  { kind: "menu", testID: "layout", label: strings.keyboardLayout, trigger: "U.S.", entries: [], onAction: noop },
  { kind: "menu", testID: "power", label: strings.power, trigger: power, entries: [], onAction: noop },
];

const BAR_ROWS: readonly BarRow[] = [
  { name: "Bar at rest, and under the pointer" },
  { name: "Pressed, or its menu open", pressed: "wifi" },
  { name: "Keyboard focus", focused: "wifi" },
  { name: "With the way to somebody else", hasOther: true },
  { name: "Increase Contrast", isStrong: true },
  { name: "Reduce Transparency", isOpaque: true },
];

const FIELD_ROWS: readonly FieldRow[] = [
  { name: "Field not focused", typed: 0, hasKeys: false },
  { name: "Focused, empty", typed: 0, hasKeys: true },
  { name: "Typed", typed: 9, hasKeys: true },
  { name: "Being checked", typed: 9, hasKeys: true, message: strings.checking },
  { name: "Refused", typed: 0, hasKeys: true, message: strings.refused, isInvalid: true },
  { name: "Caps Lock", typed: 9, hasKeys: true, message: strings.capsLock, isCapsLock: true },
  { name: "Disabled, during a wait", typed: 0, hasKeys: false, message: "Too many attempts. Wait 30 s.", isClosed: true },
  { name: "Increase Contrast", typed: 0, hasKeys: true, isStrong: true },
  { name: "Reduce Transparency", typed: 0, hasKeys: true, isOpaque: true },
];

//
// Props.
//

interface StatesProps {
  readonly look: Look;
}

//
// Style.
//

const Sheet = tiwi(Column)`
  gap-1
  p-2
`;

const Line = tiwi(Row)`
  items-center
  gap-2
`;

const Name = tiwi.text`
  w-48
  text-xs
  text-primary
`;

const Head = tiwi.text`
  w-[272px]
  text-xs
  text-secondary
`;

const Cell = tiwi.view`
  relative
  overflow-hidden
  w-[272px]
  h-[60px]
  flex
  flex-col
  items-center
  justify-center
`;

const BarCell = tiwi.view`
  absolute
  top-0
  bottom-0
  inset-s-0
  inset-e-0
`;

//
// Component.
//

const States: FC<StatesProps> = props => {
  const { look } = props;

  return (
    <Preview>
      <Sheet role="none">
        <Line role="none">
          <Name role="none">{""}</Name>
          {PICTURES.map(p => <Head key={p} role="none">{p}</Head>)}
        </Line>
        {BAR_ROWS.map(row => (
          <Line key={row.name} role="none">
            <Name role="none">{row.name}</Name>
            {PICTURES.map(p => {
              const keys: LockBarKeys | undefined = row.focused ? { stop: row.focused, request: undefined, menuKeys: { current: null }, room: "none", onOpenChange: noop } : undefined;

              return (
                <Cell key={p} role="none">
                  <LockLivePicture picture={p} w={CELL.w} h={CELL.h} isVeiled={false} />
                  <GlassLook.Provider value={{ version: look.version, isOpaque: row.isOpaque ?? look.isOpaque, isStrong: row.isStrong ?? look.isStrong, pressed: row.pressed }}>
                    <BarCell role="none">
                      <LockBar label={strings.controls} testID="states-bar" inset={14} items={ITEMS} keys={keys}>
                        {row.hasOther ? <SomebodyElse isDisabled={false} onPress={noop} /> : undefined}
                      </LockBar>
                    </BarCell>
                  </GlassLook.Provider>
                </Cell>
              );
            })}
          </Line>
        ))}
        {FIELD_ROWS.map(row => (
          <Line key={row.name} role="none">
            <Name role="none">{row.name}</Name>
            {PICTURES.map(p => (
              <Cell key={p} role="none">
                <LockLivePicture picture={p} w={CELL.w} h={CELL.h} isVeiled={false} />
                <GlassLook.Provider value={{ version: look.version, isOpaque: row.isOpaque ?? look.isOpaque, isStrong: row.isStrong ?? look.isStrong }}>
                  <LockPrompt message={row.message} isCapsLock={row.isCapsLock}>
                    <SecretField
                      label={strings.passwordFor("Ada Brennan")}
                      placeholder={strings.password}
                      size="large"
                      typed={row.typed}
                      hasKeys={row.hasKeys}
                      isInvalid={row.isInvalid ?? false}
                      isClosed={row.isClosed ?? false}
                      trailing={<LockSubmit label={strings.submit} size="small" canSubmit={row.typed > 0 && row.message === undefined} onSubmit={noop} />}
                      testID="states-field"
                    />
                  </LockPrompt>
                </GlassLook.Provider>
              </Cell>
            ))}
          </Line>
        ))}
      </Sheet>
    </Preview>
  );
};

const Whole: FC = () => {
  const k = useKnobs({
    version: knob<string>("dense", VERSIONS),
    picture: knob<string>("gold", PICTURES),
    state: knob<string>("empty", SCREEN_STATES),
    somebodyElse: knob<boolean>(false),
    increasedContrast: knob<boolean>(false),
    reducedTransparency: knob<boolean>(false),
    veil: knob<boolean>(true),
  });

  return (
    <LockOneLookScreen
      version={k.version as GlassVersion}
      picture={k.picture as LivePicture}
      state={k.state as ScreenState}
      hasOthers={k.somebodyElse}
      isStrong={k.increasedContrast}
      isOpaque={k.reducedTransparency}
      isVeiled={k.veil}
    />
  );
};

const CloseUp: FC = () => {
  const k = useKnobs({ version: knob<string>("dense", VERSIONS) });

  return <States look={{ version: k.version as GlassVersion, isOpaque: false, isStrong: false }} />;
};

//
// Entries.
//

export const OneLook = entry("Lock screen: one look for every picture", () => <Whole />, { group: GROUP, size: [W, H], padding: 0 });
export const OneLookStates = entry("Lock screen: one look, the states close up", () => <CloseUp />, { group: GROUP, size: [1900, 1040], padding: 0, background: "window" });
