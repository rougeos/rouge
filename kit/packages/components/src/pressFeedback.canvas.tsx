// T1592, a design round: a short click shows its press, and a menu flashes the chosen item. Trial
// code, for the owner to compare: the holding is done here with a timer, over the library's
// `forceState`. Once chosen it is built in the renderer and this entry goes.
import { useEffect, useMemo, useRef, useState, type FC, type ReactNode } from "react";
import type { TrackEvent } from "@rouge-kit/react";
import { entry } from "@rouge-kit/canvas";
import { bold, italic, underline, folderPlus, share, trash2, chevronRight, fileText } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Checkbox } from "./checkbox.tsx";
import { Column } from "./column.tsx";
import { ContextMenu } from "./contextMenu.tsx";
import { Dialog } from "./dialog.tsx";
import { Icon } from "./icon.tsx";
import { IconButton } from "./iconButton.tsx";
import { JoinedButtons } from "./joinedButtons.tsx";
import { Menu } from "./menu.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { PickFlashContext, type PickFlash } from "./menuList.tsx";
import { Preview, type ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Select } from "./select.tsx";
import { Sidebar } from "./sidebar.tsx";
import { SECTIONS } from "./Sidebar.canvas.tsx";
import { Switch } from "./switch.tsx";
import { PressableContext, PressFadeContext, usePressable } from "./usePressable.ts";

//
// Types.
//

type Hold = "today" | "80" | "120" | "180";
type End = "once" | "fade";
type Flash = "today" | "blink" | "tone";
type FlashTime = "60" | "100" | "150";
type ActionAt = "once" | "leaves";

//
// Constants.
//

const FADE_MS = 150;
/** A press from the keyboard has no release of its own: a press by the pointer this shortly
 *  before is the same one. */
const SAME_PRESS_MS = 250;

const HOLDS = [
  { value: "today" as const, label: "As Today" },
  { value: "80" as const, label: "80 ms" },
  { value: "120" as const, label: "120 ms" },
  { value: "180" as const, label: "180 ms" },
];
const ENDS = [
  { value: "once" as const, label: "At Once" },
  { value: "fade" as const, label: "Fade 0.15 s" },
];
const FLASHES = [
  { value: "today" as const, label: "As Today" },
  { value: "blink" as const, label: "One Blink" },
  { value: "tone" as const, label: "Stronger Tone" },
];
const FLASH_TIMES = [
  { value: "60" as const, label: "60 ms" },
  { value: "100" as const, label: "100 ms" },
  { value: "150" as const, label: "150 ms" },
];
const ACTION_AT = [
  { value: "once" as const, label: "At Once" },
  { value: "leaves" as const, label: "When the Menu Leaves" },
];

const FILE: MenuEntry[] = [
  { value: "new", label: "New Folder", icon: folderPlus },
  { value: "dialog", label: "Rename…", icon: fileText },
  { value: "share", label: "Share", icon: share },
  { separator: true },
  { value: "delete", label: "Move to Trash", icon: trash2, isDestructive: true },
];
const ARRANGE: MenuEntry[] = [
  { value: "front", label: "Bring to Front" },
  { value: "back", label: "Send to Back" },
  { value: "align", label: "Align", submenu: [
    { value: "start", label: "Start Edges" },
    { value: "center", label: "Centers" },
    { value: "end", label: "End Edges" },
  ] },
];
const EDIT: MenuEntry[] = [
  { value: "cut", label: "Cut" },
  { value: "copy", label: "Copy" },
  { value: "paste", label: "Paste" },
  { separator: true },
  { value: "dialog", label: "Rename…" },
];
const SIZES = [
  { value: "small", label: "Small" },
  { value: "medium", label: "Medium" },
  { value: "large", label: "Large" },
];

//
// Props.
//

interface Press {
  readonly force: ForcedState[] | undefined;
  readonly isFading: boolean;
  readonly onTrack: (e: TrackEvent) => void;
  readonly onPress: () => void;
}

interface PressSettings {
  /** 0: as today. */
  readonly holdMs: number;
  readonly shouldFade: boolean;
  readonly onFigures: (text: string) => void;
}

interface HeldProps extends PressSettings {
  readonly children: (force: ForcedState[] | undefined) => ReactNode;
}

interface TargetProps extends PressSettings {
  readonly isCard?: boolean;
}

interface ChoiceProps {
  readonly name: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
  p-6
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const TopLine = tiwi(Row)`
  items-start
  gap-6
`;

const Stack = tiwi(Column)`
  gap-3
  items-start
`;

const ChoiceName = tiwi.text`
  w-[130px]
  shrink-0
  text-xs
  text-secondary
`;

const Heading = tiwi.text`
  text-sm
  font-semibold
`;

const Figures = tiwi.text`
  text-xs
  text-tertiary
  tabular-nums
`;

const Note = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
  w-[760px]
`;

const Rule = tiwi.view`
  h-[0.5px]
  w-[760px]
  bg-line-1
`;

const Opening = tiwi.view`
  flex
  flex-row
  items-center
  justify-between
  w-[260px]
  h-10
  px-3
  rounded-lg
  corner-continuous
  text-primary
  bg-surface-1
  border-hairline
  border-line-1
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
`;

const Card = tiwi.view`
  flex
  flex-col
  gap-1
  w-[180px]
  p-3
  rounded-xl
  corner-continuous
  text-primary
  bg-surface-1
  border-hairline
  border-line-1
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
`;

const CardArt = tiwi.view`
  h-16
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const CardDetail = tiwi.text`
  text-xs
  text-tertiary
`;

const Chevron = tiwi.view`
  text-tertiary
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[220px]
  h-[190px]
  rounded-lg
  border-hairline
  border-line-1
  overflow-hidden
`;

const Region = tiwi.view`
  flex
  items-center
  justify-center
  w-[180px]
  h-16
  rounded-lg
  border
  border-line-2
`;

const RegionText = tiwi.text`
  text-xs
  text-secondary
`;

const MenuRoom = tiwi.view`
  h-[190px]
`;

//
// Component.
//

/** A press that stays visible for at least `holdMs`, counted from the press. It only draws: the
 *  control's own action runs at the release, as ever. */
function useHeldPress(settings: PressSettings): Press {
  const { holdMs, shouldFade, onFigures } = settings;
  const [isForced, setIsForced] = useState(false);
  const [isFading, setIsFading] = useState(false);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  const press = useRef({ downAt: 0, upAt: 0, isDown: false, visible: 0 });
  const stopTimers = () => {
    timers.current.forEach(clearTimeout);
    timers.current = [];
  };
  useEffect(() => stopTimers, []);

  const show = () => {
    stopTimers();
    setIsFading(false);
    setIsForced(holdMs > 0);
  };
  const end = () => {
    if (holdMs > 0 && shouldFade) {
      setIsFading(true);
      timers.current.push(setTimeout(() => setIsFading(false), FADE_MS * 2));
    }
    setIsForced(false);
  };
  const release = () => {
    const p = press.current;
    const held = p.upAt - p.downAt;
    p.visible = Math.max(holdMs, held);
    const rest = holdMs - held;
    if (rest > 0) {
      timers.current.push(setTimeout(end, rest));
    } else {
      end();
    }
  };
  const say = (action: number) => {
    const p = press.current;
    const fade = holdMs > 0 && shouldFade ? ` + ${FADE_MS} ms fade` : "";
    const seen = holdMs > 0 ? `${p.visible} ms${fade}` : "only while held";
    onFigures(`press to release ${p.upAt - p.downAt} ms · pressed look ${seen} · release to action ${action} ms`);
  };

  return {
    force: isForced ? ["press"] : undefined,
    isFading,
    onTrack: e => {
      const isInside = e.x >= 0 && e.y >= 0 && e.x < e.w && e.y < e.h;
      const p = press.current;
      if (e.phase === "down") {
        p.downAt = Date.now();
        p.upAt = p.downAt;
        p.isDown = true;
        show();
        return;
      }
      if (!p.isDown) {
        return;
      }
      if (e.phase === "move") {
        setIsForced(holdMs > 0 && isInside);
        return;
      }
      p.isDown = false;
      p.upAt = Date.now();
      if (e.canceled || !isInside) {
        stopTimers();
        setIsForced(false);
        return;
      }
      release();
      say(0);
    },
    onPress: () => {
      const p = press.current;
      const now = Date.now();
      if (p.isDown) {
        // The release, told before the pointer's "up": the action is at it.
        return;
      }
      if (now - p.upAt < SAME_PRESS_MS) {
        say(now - p.upAt);
        return;
      }
      // Space or Return.
      p.downAt = now;
      p.upAt = now;
      show();
      release();
      say(0);
    },
  };
}

/** Gives the one pressable control in it the held press. */
const Held: FC<HeldProps> = props => {
  const { holdMs, shouldFade, onFigures, children } = props;
  const press = useHeldPress({ holdMs, shouldFade, onFigures });
  return (
    <PressableContext.Provider value={{ onTrack: press.onTrack, onPress: press.onPress }}>
      <PressFadeContext.Provider value={press.isFading}>{children(press.force)}</PressFadeContext.Provider>
    </PressableContext.Provider>
  );
};

/** A row that opens, or a store listing's card: not library controls here, drawn for the round. */
const Target: FC<TargetProps> = props => {
  const { holdMs, shouldFade, isCard, onFigures } = props;
  const press = useHeldPress({ holdMs, shouldFade, onFigures });
  const host = usePressable({ label: isCard ? "Photo Editor" : "Storage", forceState: press.force, onPress: press.onPress, onTrack: press.onTrack });
  const spring: [number, number] | undefined = press.isFading ? [FADE_MS / 1000, 0] : undefined;
  if (isCard) {
    return (
      <Card role="button" aria-label={host["aria-label"]} focusable forceState={host.forceState} spring={spring} onPress={host.onPress} onTrack={host.onTrack} testID="pf-card">
        <CardArt role="none" />
        <text>Photo Editor</text>
        <CardDetail>Graphics</CardDetail>
      </Card>
    );
  }
  return (
    <Opening role="button" aria-label={host["aria-label"]} focusable forceState={host.forceState} spring={spring} onPress={host.onPress} onTrack={host.onTrack} testID="pf-row">
      <text>Storage</text>
      <Chevron role="none"><Icon icon={chevronRight} size={14} /></Chevron>
    </Opening>
  );
};

const Choice: FC<ChoiceProps> = props => {
  const { name, children } = props;
  return (
    <Line>
      <ChoiceName>{name}</ChoiceName>
      {children}
    </Line>
  );
};

const PressFeedback: FC = () => {
  const [hold, setHold] = useState<Hold>("120");
  const [ending, setEnding] = useState<End>("once");
  const [flash, setFlash] = useState<Flash>("blink");
  const [flashTime, setFlashTime] = useState<FlashTime>("100");
  const [actionAt, setActionAt] = useState<ActionAt>("once");
  const [controlFigures, setControlFigures] = useState("Click a control to see its figures.");
  const [menuFigures, setMenuFigures] = useState("Choose from a menu to see its figures.");
  const [chosen, setChosen] = useState("nothing yet");
  const [isRenaming, setIsRenaming] = useState(false);
  const [isOn, setIsOn] = useState(false);
  const isBusy = useRef(false);
  const releasedAt = useRef(0);
  const acted = useRef(0);
  const settings: PressSettings = { holdMs: hold === "today" ? 0 : Number(hold), shouldFade: ending === "fade", onFigures: setControlFigures };

  const act = (value: string) => {
    acted.current = Date.now();
    setChosen(value);
    if (value === "dialog") {
      setIsRenaming(true);
    }
  };
  const pickFlash = useMemo<PickFlash>(() => ({
    look: flash === "today" ? undefined : flash,
    ms: Number(flashTime),
    isBusy,
    onChoose: value => {
      releasedAt.current = Date.now();
      if (actionAt === "once") {
        act(value);
      }
    },
  }), [flash, flashTime, actionAt]);
  // The menu is closing: its standard fade follows.
  const left = (value: string) => {
    if (actionAt === "leaves") {
      act(value);
    }
    setMenuFigures(`release to action ${acted.current - releasedAt.current} ms · release to the menu closing ${Date.now() - releasedAt.current} ms, then its 0.2 s fade`);
  };

  return (
    <Page>
      <Heading>Controls</Heading>
      <Choice name="Press stays visible">
        <SegmentedControl label="Press stays visible" options={HOLDS} value={hold} testID="pf-hold" onChange={setHold} />
      </Choice>
      <Choice name="How it ends">
        <SegmentedControl label="How it ends" options={ENDS} value={ending} testID="pf-end" onChange={setEnding} />
      </Choice>
      <Preview>
        <Line>
          <Held holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures}>
            {force => <Button forceState={force} testID="pf-base">Save</Button>}
          </Held>
          <Held holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures}>
            {force => <Button variant="primary" forceState={force} testID="pf-primary">Install</Button>}
          </Held>
          <Held holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures}>
            {force => <Button variant="light" forceState={force} testID="pf-light">Cancel</Button>}
          </Held>
          <Held holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures}>
            {force => <IconButton icon={share} label="Share" forceState={force} testID="pf-icon" />}
          </Held>
          <JoinedButtons label="Format">
            {[bold, italic, underline].map((icon, i) => (
              <Held key={i} holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures}>
                {force => <IconButton icon={icon} label={["Bold", "Italic", "Underline"][i]} forceState={force} testID={`pf-joined-${i}`} />}
              </Held>
            ))}
          </JoinedButtons>
          <SegmentedControl label="View" options={[{ value: "a", label: "Icons" }, { value: "b", label: "List" }]} defaultValue="a" testID="pf-segmented" />
        </Line>
        <Line>
          <Held holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures}>
            {force => <Switch label="Wi-Fi" isChecked={isOn} forceState={force} testID="pf-switch" onChange={setIsOn} />}
          </Held>
          <Held holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures}>
            {force => <Checkbox forceState={force} testID="pf-check">Show Hidden Files</Checkbox>}
          </Held>
        </Line>
      </Preview>
      <TopLine>
        <Stack>
          <Preview>
            <Target holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures} />
            <Target holdMs={settings.holdMs} shouldFade={settings.shouldFade} onFigures={settings.onFigures} isCard />
          </Preview>
        </Stack>
        <Pane>
          <Sidebar label="Places" sections={SECTIONS} defaultSelected="home" testID="pf-sidebar" />
        </Pane>
      </TopLine>
      <Figures testID="pf-control-figures">{controlFigures}</Figures>
      <Note>A press held longer than the time ends at the release, as today, and the action always runs at the release. The sidebar is the real one: a row answers a press by its selection, and has no pressed look to hold. A segment also answers by moving the selection. The checkbox and the switch's knob do not fade with "Fade". The row that opens and the card are drawn for this page.</Note>
      <Rule role="separator" />
      <Heading>Menus</Heading>
      <Choice name="Chosen item">
        <SegmentedControl label="Chosen item" options={FLASHES} value={flash} testID="pf-flash" onChange={setFlash} />
      </Choice>
      <Choice name="Flash lasts">
        <SegmentedControl label="Flash lasts" options={FLASH_TIMES} value={flashTime} isDisabled={flash === "today"} testID="pf-flash-time" onChange={setFlashTime} />
      </Choice>
      <Choice name="The action runs">
        <SegmentedControl label="The action runs" options={ACTION_AT} value={actionAt} isDisabled={flash === "today"} testID="pf-action" onChange={setActionAt} />
      </Choice>
      <PickFlashContext.Provider value={pickFlash}>
        <Line>
          <Menu label="File" entries={FILE} testID="pf-file" trigger={<Button>File</Button>} onAction={left} />
          <Menu label="Arrange" entries={ARRANGE} testID="pf-arrange" trigger={<Button>Arrange</Button>} onAction={left} />
          <Select label="Size" options={SIZES} defaultValue="medium" width={140} testID="pf-select" onChange={left} />
          <ContextMenu label="Edit" entries={EDIT} testID="pf-context" onAction={left}>
            <Region role="none">
              <RegionText>Right-click here</RegionText>
            </Region>
          </ContextMenu>
        </Line>
      </PickFlashContext.Provider>
      <Figures testID="pf-menu-figures">{menuFigures}</Figures>
      <Figures testID="pf-chosen">{`Last action: ${chosen}. "Rename…" opens a dialog.`}</Figures>
      <Note>While an item flashes the menu takes no second choice, and Escape or a press outside changes nothing. With Reduce Motion the one blink stays: nothing moves, and it happens once.</Note>
      <MenuRoom />
      {isRenaming ? (
        <Dialog title="Rename" description="The dialog a menu item opened." confirmLabel="Rename" testID="pf-dialog" onConfirm={() => setIsRenaming(false)} onCancel={() => setIsRenaming(false)} />
      ) : undefined}
    </Page>
  );
};

export const PressFeedbackCompare = entry("Press feedback (compare)", () => <PressFeedback />, { group: "Components/Button", size: [820, 940] });
