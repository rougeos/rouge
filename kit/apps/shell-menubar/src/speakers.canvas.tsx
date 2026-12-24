// The volume overlay's three speakers, as they are today and as the icon set's filled twins draw them
// (T619), for the owner's look. Today two of the three are two layers, the inside of the speaker under
// the set's outline at 1.75, until the set has their twins; a twin is one filled shape, its lines at 2.
// This entry goes once that is settled.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { volume1, volume2, volumeX, type FilledIcon } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const SPEAKER_BODY = "M11 4.702a0.705 0.705 0 0 0 -1.203 -0.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0 -1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 0.997 0.413l3.383 3.384A0.705 0.705 0 0 0 11 19.298z";

const SPEAKERS = [
  { label: "Muted or silent", icon: volumeX, isLayered: true },
  { label: "One wave", icon: volume1, isLayered: true },
  { label: "Two waves (the same)", icon: volume2, isLayered: false },
] as const;

/** The overlay's own size, and eight times that. */
const SIZES = [18, 144] as const;

//
// Props.
//

interface SpeakerProps {
  readonly icon: FilledIcon;
  readonly size: number;
  /** Drawn as today: the body under the outline. */
  readonly isLayered: boolean;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-4
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-6
`;

const Ground = tiwi.view`
  flex
  flex-row
  items-center
  gap-6
  p-4
  bg-black
  text-white
`;

const Name = tiwi.text`
  w-[150px]
  text-xs
  text-secondary
`;

const Box = tiwi.view`
  relative
  shrink-0
`;

const Layer = tiwi.view`
  absolute
  top-0
  start-0
`;

const Words = tiwi.text`
  text-[11px]
  text-white/60
`;

//
// Component.
//

const Speaker: FC<SpeakerProps> = props => {
  const { icon, size, isLayered } = props;
  return isLayered ? (
    <Box role="none" style={{ w: size, h: size }}>
      <Layer role="none"><Icon icon={{ name: "fill", o: "", f: SPEAKER_BODY }} isFilled size={size} /></Layer>
      <Layer role="none"><Icon icon={{ name: "outline", o: icon.o }} size={size} stroke={1.75} /></Layer>
    </Box>
  ) : <Icon icon={icon} isFilled size={size} />;
};

//
// Entries.
//

export const Speakers = entry("Menu bar: the speakers, today and proposed", () => (
  <Page>
    {SPEAKERS.map(({ label, icon, isLayered }) => (
      <Line key={label}>
        <Name>{label}</Name>
        <Ground>
          <Words>Today</Words>
          {SIZES.map((size) => <Speaker key={size} icon={icon} size={size} isLayered={isLayered} />)}
          <Words>Proposed</Words>
          {SIZES.map((size) => <Speaker key={size} icon={icon} size={size} isLayered={false} />)}
        </Ground>
      </Line>
    ))}
  </Page>
), { group: "Desktop/Menu bar", size: [800, 3 * 176 + 2 * 16 + 48], padding: 24, background: "sunken" });
