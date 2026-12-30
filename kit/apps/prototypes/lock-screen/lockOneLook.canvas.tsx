// One look for the lock screen's controls and its password field, whatever is behind and whatever the
// appearance (T2743; the owner, 2026-12-30: "a sort of universal look that works on light background and
// dark backgrounds alike, based on a blurred material background like we use for windows"). It starts from
// the clear glass that the owner liked on the field. The first entry is the whole screen over each picture;
// the second the states, close up. The texts on the picture (the time, the date, the name, the line under
// the field) have their own question, over bright pictures, in the last entry.
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { arrowBigUpDash, batteryMedium, power, wifi } from "@rouge-kit/icons";
import { GlassLook, LockBar, LockInk, LockPrompt, LockSubmit, SecretField, type GlassVersion, type LockBarItem, type LockBarKeys } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { SomebodyElse } from "../../../../desktop/apps/lock/src/somebodyElse.tsx";
import { LockLivePicture, PICTURES, type LivePicture } from "./lockLivePicture.tsx";
import { inkOver, LockOneLookScreen, SCREEN_STATES, TEXT_LOOKS, type ScreenState, type TextLook } from "./lockOneLookScreen.tsx";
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
/** How small the screens of the two sheets are drawn: six pictures two by two, and seven in a row. */
const SMALL = 0.36;
const SMALLER = 0.208;
const TEXT_PICTURES: readonly LivePicture[] = [...PICTURES, "split"];
const TEXT_ROWS: readonly { readonly name: string; readonly text: TextLook }[] = [
  { name: "Today", text: "today" },
  { name: "Turns: each text by its own place", text: "ownPlace" },
  { name: "Turns: all together", text: "together" },
  { name: "White, with a shade of its shape", text: "shade" },
];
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

interface CloseUpProps {
  readonly version: GlassVersion;
}

interface SmallScreenProps {
  readonly version: GlassVersion;
  readonly picture: LivePicture;
  readonly text: TextLook;
  readonly state: ScreenState;
  readonly scale: number;
  readonly hasOthers: boolean;
  readonly isStrong: boolean;
  readonly isOpaque: boolean;
  readonly isVeiled: boolean;
  readonly timeID: string;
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

const ScreenHead = tiwi.text`
  w-[266px]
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

const Small = tiwi.view`
  relative
  overflow-hidden
`;

const Shrunk = tiwi.view`
  absolute
`;

//
// Component.
//

const SmallScreen: FC<SmallScreenProps> = props => {
  const { version, picture, text, state, scale, hasOthers, isStrong, isOpaque, isVeiled, timeID } = props;

  return (
    <Small role="none" style={{ w: W * scale, h: H * scale }}>
      <Shrunk role="none" style={{ abs: [(W * scale - W) / 2, (H * scale - H) / 2], w: W, h: H, scale }}>
        <LockOneLookScreen version={version} picture={picture} state={state} text={text} hasOthers={hasOthers} isStrong={isStrong} isOpaque={isOpaque} isVeiled={isVeiled} timeID={timeID} />
      </Shrunk>
    </Small>
  );
};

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
                {/* The line under the field turns with the picture, as on the whole screen. */}
                <LockInk.Provider value={inkOver(p, "together", row.isStrong ?? look.isStrong, row.isOpaque ?? look.isOpaque)}>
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
                </LockInk.Provider>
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
    version: knob<string>("both", ["both", ...VERSIONS]),
    picture: knob<string>("all", ["all", ...TEXT_PICTURES]),
    state: knob<string>("empty", SCREEN_STATES),
    text: knob<string>("together", TEXT_LOOKS),
    somebodyElse: knob<boolean>(false),
    increasedContrast: knob<boolean>(false),
    reducedTransparency: knob<boolean>(false),
    veil: knob<boolean>(true),
  });
  const shared = { state: k.state as ScreenState, text: k.text as TextLook, hasOthers: k.somebodyElse, isStrong: k.increasedContrast, isOpaque: k.reducedTransparency, isVeiled: k.veil };

  // One picture and one version: the screen at its size.
  if (k.picture !== "all" && k.version !== "both") {
    return <LockOneLookScreen version={k.version as GlassVersion} picture={k.picture as LivePicture} {...shared} />;
  }
  const shown = k.picture === "all" ? PICTURES : [k.picture as LivePicture];
  const versions = k.version === "both" ? VERSIONS : [k.version as GlassVersion];
  // Two pictures a row, each in its versions side by side.
  const rows = Array.from({ length: Math.ceil(shown.length / 2) }, (_, i) => shown.slice(2 * i, 2 * i + 2));

  return (
    <Sheet role="none">
      {rows.map(row => (
        <Line key={row.join()} role="none">
          {row.map(p => (
            <Column key={p} role="none">
              <Head role="none">{`${p}: ${versions.join(", then ")}`}</Head>
              <Line role="none">
                {versions.map(v => <SmallScreen key={v} timeID={`sheet-time-${p}-${v}`} version={v} picture={p} scale={SMALL} {...shared} />)}
              </Line>
            </Column>
          ))}
        </Line>
      ))}
    </Sheet>
  );
};

/** The texts on the picture, a row for each way, a column for each picture. */
const Texts: FC = () => {
  const k = useKnobs({ version: knob<string>("dense", VERSIONS), state: knob<string>("checking", SCREEN_STATES), increasedContrast: knob<boolean>(false), reducedTransparency: knob<boolean>(false) });

  return (
    <Sheet role="none">
      <Line role="none">
        {TEXT_PICTURES.map(p => <ScreenHead key={p} role="none">{p}</ScreenHead>)}
      </Line>
      {TEXT_ROWS.map(row => (
        <Column key={row.text} role="none">
          <Head role="none">{row.name}</Head>
          <Line role="none">
            {TEXT_PICTURES.map(p => (
              <SmallScreen key={p} timeID={`texts-time-${p}-${row.text}`} version={k.version as GlassVersion} picture={p} text={row.text} state={k.state as ScreenState} scale={SMALLER} hasOthers={false} isStrong={k.increasedContrast} isOpaque={k.reducedTransparency} isVeiled />
            ))}
          </Line>
        </Column>
      ))}
    </Sheet>
  );
};

const CloseUp: FC<CloseUpProps> = props => {
  const { version } = props;
  const k = useKnobs({ version: knob<string>(version, VERSIONS) });

  return <States look={{ version: k.version as GlassVersion, isOpaque: false, isStrong: false }} />;
};

//
// Entries.
//

export const OneLook = entry("Lock screen: one look for every picture", () => <Whole />, { group: GROUP, size: [1920, 960], padding: 0, background: "window" });
export const OneLookStates = entry("Lock screen: one look, the states close up", () => <CloseUp version="dense" />, { group: GROUP, size: [1900, 1040], padding: 0, background: "window" });
export const OneLookStatesClear = entry("Lock screen: one look, the states close up, clear", () => <CloseUp version="clear" />, { group: GROUP, size: [1900, 1040], padding: 0, background: "window" });
export const OneLookTexts = entry("Lock screen: the texts over bright pictures", () => <Texts />, { group: GROUP, size: [1940, 800], padding: 0, background: "window" });
