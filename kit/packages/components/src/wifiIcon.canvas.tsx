// The Wi-Fi icon (T676), for the owner to judge: our own drawing from the menu bar's round (T430),
// its three weaker levels and its off form (kit/design/icons/solid/wifi.mjs), at 16, 20 and 32 pt,
// in light and dark, on the menu bar's black, on a window's chrome and on a row selected in the
// accent; and in a list of networks, at the 16 pt a row draws. The control sets how strong the bars
// that are not lit are drawn.
//
// While that strength is being chosen, the entry draws the faint layer itself, over the lit one, so
// that the control moves it with no build. The rows are the entry's own too, in the list's
// selected look: the list draws its icons from the renderer's side.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { lock, wifi, wifiHigh, wifiLow, wifiOff, wifiZero, type FilledIcon } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";

//
// Types.
//

type Faint = "20" | "30" | "40";

interface Level {
  readonly icon: FilledIcon;
  readonly caption: string;
}

interface Network {
  readonly name: string;
  readonly icon: FilledIcon;
  readonly isLocked: boolean;
}

//
// Constants.
//

const LEVELS: readonly Level[] = [
  { icon: wifi, caption: "Full" },
  { icon: wifiHigh, caption: "Good" },
  { icon: wifiLow, caption: "Weak" },
  { icon: wifiZero, caption: "None" },
  { icon: wifiOff, caption: "Off" },
];

const SIZES: readonly number[] = [16, 20, 32];

const FAINTS: readonly Faint[] = ["20", "30", "40"];

/** Made up: no real network. */
const NETWORKS: readonly Network[] = [
  { name: "Home", icon: wifi, isLocked: true },
  { name: "Studio 5G", icon: wifiHigh, isLocked: true },
  { name: "Café on Main", icon: wifiLow, isLocked: false },
  { name: "Neighbors", icon: wifiZero, isLocked: true },
];
const CHOSEN = "Studio 5G";

//
// Props.
//

interface DrawingProps {
  readonly icon: FilledIcon;
  readonly size: number;
  /** The strength of the bars that are not lit, from 0 to 1. */
  readonly faint: number;
}

interface LevelsProps {
  readonly size: number;
  readonly faint: number;
}

interface AppearanceColumnProps {
  readonly appearance: "light" | "dark";
  readonly faint: number;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
`;

const Appearances = tiwi(Row)`
  items-start
  gap-4
`;

const Sheet = tiwi(Column)`
  gap-4
  p-4
  rounded-xl
  corner-continuous
  bg-surface-1
`;

const Block = tiwi(Column)`
  gap-1.5
`;

const Ground = tiwi(Column)`
  gap-2
  p-3
  w-[340px]
  rounded-lg
  corner-continuous

  ${{
    ground: {
      bar: `
        bg-black
        text-white/90
      `,
      window: `
        bg-chrome
        text-primary
      `,
      content: `
        bg-window-content
        text-primary
      `,
    },
  }}
`;

const Strip = tiwi(Row)`
  items-center
  h-10

  ${{
    isSelected: `
      px-1.5
      rounded-md
      corner-continuous
      bg-accent
      text-accent-ink
    `,
  }}
`;

const Cell = tiwi(Row)`
  items-center
  justify-center
  w-0
  grow
`;

const Box = tiwi.view`
  relative
  shrink-0
`;

const FaintLayer = tiwi.icon`
  absolute
  left-0
  top-0
`;

const NetworkRow = tiwi(Row)`
  items-center
  gap-2
  h-7
  px-1.5
  rounded-md
  corner-continuous

  ${{
    isSelected: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

const NetworkName = tiwi.text`
  w-0
  grow
  text-xs
`;

const Captions = tiwi(Row)`
  px-3
`;

const Caption = tiwi.text`
  w-0
  grow
  text-xs
  text-center
  text-secondary
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

//
// Component.
//

const Drawing: FC<DrawingProps> = props => {
  const { icon, size, faint } = props;

  return (
    <Box style={{ w: size, h: size }}>
      <Icon icon={icon} isFilled size={size} />
      {icon.faint ? <FaintLayer glyph={{ o: "", f: icon.faint }} filled style={{ w: size, h: size, opacity: faint }} role="none" /> : undefined}
    </Box>
  );
};

const Levels: FC<LevelsProps> = props => {
  const { size, faint } = props;

  return LEVELS.map(level => <Cell key={level.caption}><Drawing icon={level.icon} size={size} faint={faint} /></Cell>);
};

const AppearanceColumn: FC<AppearanceColumnProps> = props => {
  const { appearance, faint } = props;

  return (
    <Sheet appearance={appearance}>
      <Block>
        <Label>On the menu bar's black: 16, 20 and 32 pt</Label>
        <Ground $ground="bar">
          {SIZES.map(size => <Strip key={size}><Levels size={size} faint={faint} /></Strip>)}
        </Ground>
        <Captions>{LEVELS.map(level => <Caption key={level.caption}>{level.caption}</Caption>)}</Captions>
      </Block>
      <Block>
        <Label>On a window</Label>
        <Ground $ground="window">
          {SIZES.map(size => <Strip key={size}><Levels size={size} faint={faint} /></Strip>)}
        </Ground>
      </Block>
      <Block>
        <Label>On a selected row</Label>
        <Ground $ground="content">
          {SIZES.map(size => <Strip key={size} $isSelected><Levels size={size} faint={faint} /></Strip>)}
        </Ground>
      </Block>
      <Block>
        <Label>In a list of networks</Label>
        <Ground $ground="content">
          {NETWORKS.map(network => (
            <NetworkRow key={network.name} $isSelected={network.name === CHOSEN}>
              <Drawing icon={network.icon} size={16} faint={faint} />
              <NetworkName>{network.name}</NetworkName>
              {network.isLocked ? <Icon icon={lock} size={14} /> : undefined}
            </NetworkRow>
          ))}
        </Ground>
      </Block>
    </Sheet>
  );
};

const WifiIconPage: FC = () => {
  const k = useKnobs({ faint: knob<Faint>("30", FAINTS) });
  const faint = Number(k.faint) / 100;

  return (
    <Page>
      <Control>
        <Label>Bars that are not lit</Label>
        <SegmentedControl
          label="Bars that are not lit"
          options={FAINTS.map(value => ({ value, label: `${value}%` }))}
          value={k.faint}
          size="small"
          testID="wifi-faint"
          onChange={value => setKnobs({ faint: value })}
        />
      </Control>
      <Appearances>
        <AppearanceColumn appearance="light" faint={faint} />
        <AppearanceColumn appearance="dark" faint={faint} />
      </Appearances>
    </Page>
  );
};

//
// Entries.
//

export const WifiIcon = entry("Wi-Fi icon", () => <WifiIconPage />, { group: "Foundations/Icons", size: "content" });
