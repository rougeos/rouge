// The accent a person chooses (T1530, design/accent.md): six of them around the circle, in light and in dark, on
// what carries it. Each sheet is a picture in its own accent, since a window has the one that the person chose.
// Which are offered is not settled: these are the six that the rule was tried with.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import * as icons from "@rouge-kit/icons";
import { decodedImage, Image, renderPicture, useDisplayScale, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Checkbox } from "./checkbox.tsx";
import { Column } from "./column.tsx";
import { FolderIcon } from "./folderIcon.tsx";
import { IconButton } from "./iconButton.tsx";
import { Preview } from "./preview.tsx";
import { ProgressBar } from "./progressBar.tsx";
import { RadioGroup } from "./radioGroup.tsx";
import { Row } from "./row.tsx";
import { Slider } from "./slider.tsx";
import { Spinner } from "./spinner.tsx";
import { Switch } from "./switch.tsx";
import { TextInput } from "./textInput.tsx";
import { WindowControl } from "./windowControl.tsx";

//
// Constants.
//

const ACCENTS = ["#f0b100", "#00c950", "#00bba7", "#2b7fff", "#8e51ff", "#fb2c36"] as const;
const APPEARANCES = ["light", "dark"] as const;
const SHEET = { width: 420, height: 162 };

//
// Props.
//

interface PictureOfSheetProps {
  readonly accent: string;
  readonly appearance: (typeof APPEARANCES)[number];
}

//
// Style.
//

const Sheets = tiwi(Column)`
  gap-3
`;

const Pair = tiwi(Row)`
  gap-3
`;

const Place = tiwi.view`
  rounded-xl
  corner-continuous
  overflow-hidden
`;

const Paper = tiwi(Column)`
  w-full
  h-full
  p-3
  gap-2.5
  bg-surface-1
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Third = tiwi.view`
  flex-1
`;

const Selected = tiwi(Row)`
  flex-1
  items-center
  h-7
  px-2
  gap-2
  rounded-md
  corner-continuous
  bg-accent
`;

const Tinted = tiwi(Selected)`
  bg-accent-tint
`;

const TitleOnAccent = tiwi.text`
  text-sm
  text-accent-ink
`;

const Title = tiwi.text`
  text-sm
  text-primary
`;

const Count = tiwi(Row)`
  items-center
  h-4
  px-1.5
  rounded-full
  bg-accent-ink
`;

const CountText = tiwi.text`
  text-xs
  text-on-accent-ink
`;

const Second = tiwi.text`
  text-xs
  text-secondary
`;

const SelectedText = tiwi.text`
  text-sm
  text-primary
  bg-selection
`;

//
// Component.
//

const Sheet: FC = () => (
  <Preview>
    <Paper>
      <Line>
        <WindowControl kind="close" />
        <WindowControl kind="minimize" />
        <WindowControl kind="zoom" />
        <IconButton icon={icons.settings} label="Settings" variant="primary" />
        <IconButton icon={icons.settings} label="Settings" variant="primary" forceState={["press"]} />
        <Checkbox label="Remember" isInitiallyChecked />
        <RadioGroup label="Size" defaultValue="a" options={[{ value: "a", label: "Small" }]} />
        <Switch label="Wi-Fi" isInitiallyChecked />
        <FolderIcon kind="downloads" size={32} />
      </Line>
      <Line>
        <Third><Slider label="Volume" defaultValue={60} /></Third>
        <Third><ProgressBar label="Copying" value={0.6} /></Third>
        <Third><ProgressBar label="Waiting" value={undefined} /></Third>
      </Line>
      <Line>
        <Third><TextInput label="Name" value="" forceState={["focus"]} /></Third>
        <SelectedText>Selected text</SelectedText>
      </Line>
      <Line>
        <Selected>
          <FolderIcon size={20} isSelected />
          <TitleOnAccent>Selected</TitleOnAccent>
          <Count><CountText>12</CountText></Count>
        </Selected>
        <Tinted>
          <FolderIcon size={20} />
          <Title>Tinted</Title>
          <Second>Second words</Second>
        </Tinted>
      </Line>
    </Paper>
  </Preview>
);

const PictureOfSheet: FC<PictureOfSheetProps> = props => {
  const { accent, appearance } = props;
  const scale = useDisplayScale();
  const [picture, setPicture] = useState<DecodedImage | string>();

  useEffect(() => {
    let isShown = true;
    void renderPicture(<Sheet />, { ...SHEET, scale, appearance, accent }).then(({ width, height, pixels }) => {
      // The sheet is opaque: blue and red change places, and no more.
      const rgba = Uint8Array.from(pixels, (_, i) => pixels[i % 4 === 0 ? i + 2 : i % 4 === 2 ? i - 2 : i]!);
      const made = decodedImage({ width, height, rgba });
      if (isShown) setPicture(made.kind === "decoded" ? made.image : made.kind);
    }).catch(error => isShown && setPicture(`Not drawn: ${error}`));
    return () => {
      isShown = false;
    };
  }, [accent, appearance, scale]);

  return (
    <Place role="image" aria-label={`${accent}, ${appearance}`} style={{ w: SHEET.width, h: SHEET.height }}>
      {picture === undefined ? <Spinner label="Drawing" /> : typeof picture === "string" ? <Second>{picture}</Second> : (
        <Image source={{ pixels: picture }} isDecorative style={{ w: SHEET.width, h: SHEET.height }} />
      )}
    </Place>
  );
};

//
// Entries.
//

export const Accents = entry("Six accents, on what carries them", () => (
  <Sheets>
    {ACCENTS.map(accent => (
      <Pair key={accent}>
        {APPEARANCES.map(appearance => <PictureOfSheet key={appearance} accent={accent} appearance={appearance} />)}
      </Pair>
    ))}
  </Sheets>
), { group: "Foundations/Color", size: "content", moving: true });
