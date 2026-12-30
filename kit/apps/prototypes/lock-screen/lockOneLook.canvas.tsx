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
import { LockLivePicture, type LivePicture } from "./lockLivePicture.tsx";
import { PICTURE_NAMES, pictureNamed, SHOWN_PICTURES } from "./lockPictureNames.ts";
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
/** As wide as is whole beside the thread in a preview; screens two in a row, or one alone, fit it. */
const WIDE = 1030;
const PAIR = (WIDE - 8) / 2 / W;
const ONE = WIDE / W;
/** A sheet's choices, as its controls call them. */
const BOTH = "Both, side by side";
const GLASS: Readonly<Record<string, readonly GlassVersion[]>> = { [BOTH]: VERSIONS, "Dense (darker)": ["dense"], "Clear (lighter)": ["clear"] };
const VERSION_NAMES: Readonly<Record<GlassVersion, string>> = { dense: "Dense (darker)", clear: "Clear (lighter)" };
const ALL_PICTURES = "All seven";
const ALL_TEXTS = "All four, side by side";
const TEXT_NAMES: Readonly<Record<TextLook, string>> = {
  together: "Turns light or dark, all texts together",
  ownPlace: "Turns light or dark, each text by its place",
  shade: "Stays white, with a shade behind",
  today: "As today (always white)",
};
const STATE_NAMES: Readonly<Record<ScreenState, string>> = {
  empty: "Nothing typed",
  typed: "Password typed",
  checking: "Checking",
  refused: "Wrong password",
  capsLock: "Caps Lock on",
  wait: "Too many tries",
  menu: "Wi-Fi menu open",
};
const stateNamed = (name: string): ScreenState => SCREEN_STATES.find(state => STATE_NAMES[state] === name) ?? "empty";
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
  readonly pictures: readonly LivePicture[];
}

interface CloseUpProps {
  readonly version: GlassVersion;
}

interface Shot {
  readonly key: string;
  readonly caption: string;
  readonly version: GlassVersion;
  readonly picture: LivePicture;
  readonly text: TextLook;
}

interface ShotsProps {
  readonly shots: readonly Shot[];
  readonly state: ScreenState;
  readonly hasOthers: boolean;
  readonly isStrong: boolean;
  readonly isOpaque: boolean;
  readonly isVeiled: boolean;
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
  w-36
  whitespace-normal
  text-xs
  text-primary
`;

const Head = tiwi.text`
  w-[272px]
  text-xs
  text-secondary
`;

const Grid = tiwi(Row)`
  flex-wrap
  w-[1030px]
  gap-2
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

/** Screens of the locked screen: one alone as large as is whole here, more of them two in a row. */
const Shots: FC<ShotsProps> = props => {
  const { shots, state, hasOthers, isStrong, isOpaque, isVeiled } = props;
  const scale = shots.length === 1 ? ONE : PAIR;

  // `abs`: start, top.
  return (
    <Sheet role="none">
      <Grid role="none">
        {shots.map(shot => (
          <Column key={shot.key} role="none">
            <Head role="none">{shot.caption}</Head>
            <Small role="none" style={{ w: W * scale, h: H * scale }}>
              <Shrunk role="none" style={{ abs: [(W * scale - W) / 2, (H * scale - H) / 2], w: W, h: H, scale }}>
                {/* In a row of screens each time has a name of its own, or the gold would draw one of them only, and
                    the gold stands still; alone, the screen is the lock program's own, moving. */}
                <LockOneLookScreen version={shot.version} picture={shot.picture} state={state} text={shot.text} hasOthers={hasOthers} isStrong={isStrong} isOpaque={isOpaque} isVeiled={isVeiled} timeID={shots.length === 1 ? undefined : `time-${shot.key}`} />
              </Shrunk>
            </Small>
          </Column>
        ))}
      </Grid>
    </Sheet>
  );
};

const States: FC<StatesProps> = props => {
  const { look, pictures } = props;
  // Three pictures across, which is as many as are whole beside the thread.
  const blocks = Array.from({ length: Math.ceil(pictures.length / 3) }, (_, i) => pictures.slice(3 * i, 3 * i + 3));

  return (
    <Preview>
      <Sheet role="none">
        {blocks.map(block => (
          <Column key={block.join()} role="none">
            <Line role="none">
              <Name role="none">{""}</Name>
              {block.map(p => <Head key={p} role="none">{PICTURE_NAMES[p]}</Head>)}
            </Line>
            {BAR_ROWS.map(row => (
              <Line key={row.name} role="none">
                <Name role="none">{row.name}</Name>
                {block.map(p => {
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
                {block.map(p => (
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
          </Column>
        ))}
      </Sheet>
    </Preview>
  );
};

const Whole: FC = () => {
  const k = useKnobs({
    "Glass version": knob<string>(BOTH, Object.keys(GLASS)),
    "Picture": knob<string>(ALL_PICTURES, [ALL_PICTURES, ...Object.values(PICTURE_NAMES)]),
    "Text colour": knob<string>(TEXT_NAMES.together, Object.values(TEXT_NAMES)),
    "Screen state": knob<string>(STATE_NAMES.empty, Object.values(STATE_NAMES)),
    "Someone else can sign in": knob<boolean>(false),
    "Increase Contrast": knob<boolean>(false),
    "Reduce Transparency": knob<boolean>(false),
    "Dim the picture by 30%": knob<boolean>(true),
  });
  const pictures = k["Picture"] === ALL_PICTURES ? SHOWN_PICTURES : [pictureNamed(k["Picture"])];
  const text = TEXT_LOOKS.find(t => TEXT_NAMES[t] === k["Text colour"]) ?? "together";
  const shots = pictures.flatMap(picture => GLASS[k["Glass version"]]!.map(version => (
    { key: `${picture}-${version}`, caption: `${PICTURE_NAMES[picture]} · ${VERSION_NAMES[version]}`, version, picture, text }
  )));

  return <Shots shots={shots} state={stateNamed(k["Screen state"])} hasOthers={k["Someone else can sign in"]} isStrong={k["Increase Contrast"]} isOpaque={k["Reduce Transparency"]} isVeiled={k["Dim the picture by 30%"]} />;
};

/** The texts on the picture: each picture with each way of drawing them. */
const Texts: FC = () => {
  const k = useKnobs({
    "Glass version": knob<string>(VERSION_NAMES.dense, Object.keys(GLASS)),
    "Picture": knob<string>(ALL_PICTURES, [ALL_PICTURES, ...Object.values(PICTURE_NAMES)]),
    "Text colour": knob<string>(ALL_TEXTS, [ALL_TEXTS, ...Object.values(TEXT_NAMES)]),
    "Screen state": knob<string>(STATE_NAMES.checking, Object.values(STATE_NAMES)),
    "Increase Contrast": knob<boolean>(false),
    "Reduce Transparency": knob<boolean>(false),
  });
  const pictures = k["Picture"] === ALL_PICTURES ? SHOWN_PICTURES : [pictureNamed(k["Picture"])];
  const texts = k["Text colour"] === ALL_TEXTS ? TEXT_LOOKS : [TEXT_LOOKS.find(t => TEXT_NAMES[t] === k["Text colour"]) ?? "together"];
  const versions = GLASS[k["Glass version"]]!;
  const shots = pictures.flatMap(picture => texts.flatMap(text => versions.map(version => (
    { key: `${picture}-${text}-${version}`, caption: [PICTURE_NAMES[picture], TEXT_NAMES[text], ...(versions.length > 1 ? [VERSION_NAMES[version]] : [])].join(" · "), version, picture, text }
  ))));

  return <Shots shots={shots} state={stateNamed(k["Screen state"])} hasOthers={false} isStrong={k["Increase Contrast"]} isOpaque={k["Reduce Transparency"]} isVeiled />;
};

const CloseUp: FC<CloseUpProps> = props => {
  const { version } = props;
  const k = useKnobs({
    "Glass version": knob<string>(VERSION_NAMES[version], Object.values(VERSION_NAMES)),
    "Picture": knob<string>(ALL_PICTURES, [ALL_PICTURES, ...Object.values(PICTURE_NAMES)]),
  });
  const chosen = VERSIONS.find(v => VERSION_NAMES[v] === k["Glass version"]) ?? version;
  const pictures = k["Picture"] === ALL_PICTURES ? SHOWN_PICTURES : [pictureNamed(k["Picture"])];

  return <States look={{ version: chosen, isOpaque: false, isStrong: false }} pictures={pictures} />;
};

//
// Entries.
//

export const OneLook = entry("Lock screen: one look for every picture", () => <Whole />, { group: GROUP, size: "content", padding: 0, background: "window" });
export const OneLookStates = entry("Lock screen: one look, the states close up", () => <CloseUp version="dense" />, { group: GROUP, size: "content", padding: 0, background: "window" });
export const OneLookStatesClear = entry("Lock screen: one look, the states close up, clear", () => <CloseUp version="clear" />, { group: GROUP, size: "content", padding: 0, background: "window" });
export const OneLookTexts = entry("Lock screen: the texts over bright pictures", () => <Texts />, { group: GROUP, size: "content", padding: 0, background: "window" });
