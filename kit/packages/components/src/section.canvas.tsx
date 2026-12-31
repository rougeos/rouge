// Section, SectionRow and SectionPart: the kinds of row, the states of a row that opens, parts
// that are no rows, rows that act and say how something stands, long content and the
// cases that look odd (a disabled row, a row with nothing at its end, a section of one row).
// All names and figures are made up.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { box, hardDrive, user, type Icon as Glyph } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Preview, type ForcedState } from "./preview.tsx";
import { Row } from "./row.tsx";
import { Section } from "./section.tsx";
import { SectionPart } from "./sectionPart.tsx";
import { SectionRow } from "./sectionRow.tsx";
import { Select } from "./select.tsx";
import { Slider } from "./slider.tsx";
import { Switch } from "./switch.tsx";

//
// Constants.
//

const STATES: readonly { readonly title: string; readonly forceState: ForcedState[] }[] = [
  { title: "Pressed", forceState: ["press"] },
  { title: "Keyboard focus", forceState: ["focus"] },
];
const PLACES = ["First", "Middle", "Last"];
const LEVELS = [62, 55, 48, 41, 36, 30, 44, 61, 78, 90, 86, 79];

//
// Props.
//

interface TileProps {
  readonly glyph: Glyph;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-[480px]
  gap-4
`;

const Narrow = tiwi(Column)`
  w-[260px]
  gap-4
`;

const Square = tiwi.view`
  flex
  items-center
  justify-center
  size-7
  rounded-[7px]
  corner-continuous
  text-white
  bg-linear-to-b
  from-[#509CFE]
  to-[#2D54D3]
`;

const SliderBox = tiwi.view`
  w-full
`;

const Figure = tiwi(Column)`
  gap-2
  w-full
`;

const Heading = tiwi.text`
  text-xs
  text-primary
`;

const Bars = tiwi(Row)`
  items-end
  gap-1
  h-16
`;

const Bar = tiwi.view`
  flex-1
  rounded-[2px]
  bg-accent
`;

//
// Component.
//

const Tile: FC<TileProps> = props => {
  const { glyph } = props;
  return <Square role="none"><Icon icon={glyph} size={17} /></Square>;
};

// A made-up chart, as a part of a section draws one.
const Levels: FC = () => (
  <Figure role="group" aria-label="Battery level">
    <Heading role="heading">Battery Level</Heading>
    <Bars role="image" aria-label="62% falling to 30%, then rising to 79%">
      {LEVELS.map((level, at) => <Bar key={at} role="none" style={{ h: (level / 100) * 64 }} />)}
    </Bars>
  </Figure>
);

//
// Entries.
//

const settings = { group: "Components/Section", size: "content" } as const;

export const Rows = entry("Section", () => (
  <Preview>
    <Page>
      <Section title="Network" note="A note under the panel. It wraps when it is longer than the panel is wide, in the secondary ink.">
        <SectionRow label="Wi-Fi" isLabelOfControl><Switch label="Wi-Fi" isChecked size="small" /></SectionRow>
        <SectionRow label="Address" value="192.0.2.14" />
        <SectionRow label="Region" isLabelOfControl>
          <Select label="Region" size="small" value="north" options={[{ value: "north", label: "North" }, { value: "south", label: "South" }]} />
        </SectionRow>
        <SectionRow label="Saved Settings" detail="Set back to what they were at first"><Button size="small">Reset</Button></SectionRow>
        <SectionRow label="Volume" isWide isLabelOfControl>
          <SliderBox role="none"><Slider label="Volume" value={0.6} min={0} max={1} size="small" /></SliderBox>
        </SectionRow>
      </Section>
      <Section title="Storage">
        <SectionRow picture={<Tile glyph={hardDrive} />} label="Operating System" value="24 GB" isAlignedNumber />
        <SectionRow picture={<Tile glyph={box} />} label="Reserved Space" detail="For updates and emergencies" value="8 GB" isAlignedNumber />
        <SectionRow picture={<Tile glyph={user} />} label="Other People" value="60 GB" isAlignedNumber onPress={() => {}} />
        <SectionRow label="Show All" spokenLabel="Show All Storage" onPress={() => {}} />
      </Section>
    </Page>
  </Preview>
), settings);

export const Opening = entry("Section: rows that open", () => (
  <Preview>
    <Page>
      {STATES.map(state => PLACES.map((place, at) => (
        <Section key={`${state.title}-${place}`} title={`${state.title}: ${place.toLowerCase()} row`}>
          {PLACES.map((name, i) => (
            <SectionRow key={name} label={`${name} row`} value="12 GB" forceState={i === at ? state.forceState : undefined} onPress={() => {}} />
          ))}
        </Section>
      )))}
    </Page>
  </Preview>
), settings);

export const Parts = entry("Section: parts that are no rows", () => (
  <Preview>
    <Page>
      <Section title="Alone">
        <SectionPart><Levels /></SectionPart>
      </Section>
      <Section title="First">
        <SectionPart><Levels /></SectionPart>
        <SectionRow label="Last Charged" value="Yesterday" />
      </Section>
      <Section title="In the middle">
        <SectionRow label="Time Remaining" value="About 4 hours" />
        <SectionPart><Levels /></SectionPart>
        <SectionRow label="Last Charged" value="Yesterday" />
      </Section>
      <Section title="Last">
        <SectionRow label="Time Remaining" value="About 4 hours" />
        <SectionPart><Levels /></SectionPart>
      </Section>
      <Section title="Found by a search">
        <SectionPart isMarked><Levels /></SectionPart>
        <SectionRow label="Last Charged" value="Yesterday" />
      </Section>
    </Page>
  </Preview>
), settings);

export const Acting = entry("Section: rows that act and say how they stand", () => (
  <Preview>
    <Page>
      <Section title="Networks">
        <SectionRow label="Harbor" detail="Saved" isAction onPress={() => {}} />
        <SectionRow label="Meadow" isAction forceState={["press"]} onPress={() => {}} />
        <SectionRow label="Orchard" isAction forceState={["focus"]} onPress={() => {}} />
        <SectionRow label="Show All" spokenLabel="Show All Networks" onPress={() => {}} />
      </Section>
      <Section title="Software" note="Checked a minute ago." isStatus>
        <SectionRow label="System Update" detail="Downloading" value="42%" isStatus />
        <SectionRow label="Up to date" isStatus><Button size="small">Check Now</Button></SectionRow>
      </Section>
    </Page>
  </Preview>
), settings);

export const Long = entry("Section: long content", () => (
  <Preview>
    <Narrow>
      <Section title="A title that is longer than a narrow window is wide" note="A note.">
        <SectionRow label="A label that is much too long to stand on one line" value="12 GB" />
        <SectionRow label="Folder" value="Projects/Virtual machines/Test machine with a long name" />
        <SectionRow label="A label and a value that are both too long for the row" value="A value that does not fit half of it either" />
        <SectionRow picture={<Tile glyph={box} />} label="A long label beside a picture and a chevron" detail="With a line under it that wraps too" value="128 GB on disk" onPress={() => {}} />
        <SectionRow label="Keep the files of the last few weeks" isLabelOfControl><Switch label="Keep the files of the last few weeks" size="small" /></SectionRow>
      </Section>
      <Section title="הגדרות">
        <SectionRow label="שם המכשיר" detail="שורה נוספת מתחת לשם" value="מחשב" onPress={() => {}} />
      </Section>
    </Narrow>
  </Preview>
), settings);

export const Edges = entry("Section: states and odd cases", () => (
  <Preview>
    <Page>
      <Section title="Disabled">
        <SectionRow picture={<Tile glyph={user} />} label="Opens nothing now" detail="A row that opens, disabled" value="12 GB" isDisabled onPress={() => {}} />
        <SectionRow label="A setting that cannot be changed" isDisabled isLabelOfControl>
          <Switch label="A setting that cannot be changed" isDisabled size="small" />
        </SectionRow>
      </Section>
      <Section title="Found by a search, and something wrong">
        <SectionRow label="The first row, marked" isMarked />
        <SectionRow label="A middle row, marked" isMarked />
        <SectionRow label="Backup" detail="Not saved: the disk is full" isWarning value="Yesterday" />
      </Section>
      <Section title="One row, with nothing at its end">
        <SectionRow label="Only a label" detail="No value, no control, nothing to press" />
      </Section>
      <Section>
        <SectionRow label="A section with no title" onPress={() => {}} />
      </Section>
    </Page>
  </Preview>
), settings);
