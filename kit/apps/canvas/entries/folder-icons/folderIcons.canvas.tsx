// The folder's design round (T1128). The owner, 2026-12-26: "Not fully convinced by the new folder
// icon. Give me options." Four folders, each in a list at 16, alone at 64 and in a grid at 96, among
// the documents settled before it; a knob gives them another accent.
import { type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { type Drawing, imageFile, lineFolder, oneSheetFolder, paleFrontFolder, pdfFile, textFile, twoSheetsFolder } from "./drawings.ts";
import { type Accent, FolderIcon } from "./folderIcon.tsx";

//
// Constants.
//

const FOLDERS = [
  { name: "1  Line", drawing: lineFolder },
  { name: "2  Pale front", drawing: paleFrontFolder },
  { name: "3  Color, one sheet", drawing: oneSheetFolder },
  { name: "4  Color, two sheets", drawing: twoSheetsFolder },
] as const;

// What stands in the views: a name, and a document's drawing or none for a folder.
const ITEMS: readonly { readonly name: string; readonly file?: Drawing }[] = [
  { name: "Atlas" },
  { name: "Projects" },
  { name: "Coast.jpg", file: imageFile },
  { name: "Invoice.pdf", file: pdfFile },
  { name: "Archive" },
  { name: "Notes.txt", file: textFile },
];

const SELECTED = "Projects";

//
// Props.
//

interface OptionProps {
  readonly name: string;
  readonly drawing: Drawing;
  readonly accent: Accent;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-6
  bg-window-content
`;

const Pair = tiwi(Row)`
  gap-8
`;

const Option = tiwi(Column)`
  gap-2
`;

const OptionName = tiwi.text`
  text-sm
  text-secondary
`;

const Views = tiwi(Row)`
  gap-4
`;

const Side = tiwi(Column)`
  w-[160px]
  gap-5
`;

const Line = tiwi(Row)`
  h-6
  px-2
  gap-2
  items-center
  rounded-md

  ${{
    ground: {
      none: ``,
      yellow: `bg-accent`,
      blue: `
        bg-[#2b7fff]
        dark:bg-[#155dfc]
      `,
    },
  }}
`;

const Detail = tiwi(Column)`
  items-center
`;

const Grid = tiwi(Column)`
  gap-1
`;

const Tile = tiwi(Column)`
  w-[128px]
  py-2
  gap-1.5
  items-center
  rounded-lg
  corner-continuous

  ${{
    ground: {
      none: ``,
      yellow: `bg-accent`,
      blue: `
        bg-[#2b7fff]
        dark:bg-[#155dfc]
      `,
    },
  }}
`;

const Name = tiwi.text`
  text-sm

  ${{
    ink: {
      none: `text-primary`,
      yellow: `text-accent-ink`,
      blue: `text-white`,
    },
  }}
`;

//
// Component.
//

const FolderOption: FC<OptionProps> = props => {
  const { name, drawing, accent } = props;

  const icon = (item: (typeof ITEMS)[number], size: 16 | 96) => (
    <FolderIcon drawing={item.file ?? drawing} size={size} accent={accent} isDocument={!!item.file} isSelected={item.name === SELECTED} />
  );
  const ground = (item: (typeof ITEMS)[number]) => (item.name === SELECTED ? accent : "none");

  return (
    <Option>
      <OptionName>{name}</OptionName>
      <Views>
        <Side>
          <Column>
            {ITEMS.map(item => (
              <Line key={item.name} $ground={ground(item)}>
                {icon(item, 16)}
                <Name $ink={ground(item)}>{item.name}</Name>
              </Line>
            ))}
          </Column>
          <Detail>
            <FolderIcon drawing={drawing} size={64} accent={accent} isDocument={false} isSelected={false} />
          </Detail>
        </Side>
        <Grid>
          {[ITEMS.slice(0, 3), ITEMS.slice(3)].map(items => (
            <Row key={items[0]!.name}>
              {items.map(item => (
                <Tile key={item.name} $ground={ground(item)}>
                  {icon(item, 96)}
                  <Name $ink={ground(item)}>{item.name}</Name>
                </Tile>
              ))}
            </Row>
          ))}
        </Grid>
      </Views>
    </Option>
  );
};

const FolderOptions: FC = () => {
  const { accent } = useKnobs({ accent: knob<Accent>("yellow", ["yellow", "blue"]) });

  return (
    <Page>
      {[FOLDERS.slice(0, 2), FOLDERS.slice(2)].map(pair => (
        <Pair key={pair[0]!.name}>
          {pair.map(option => <FolderOption key={option.name} name={option.name} drawing={option.drawing} accent={accent} />)}
        </Pair>
      ))}
    </Page>
  );
};

//
// Entries.
//

export const Options = entry("Folder icon: four options", () => <FolderOptions />, { group: "Design/Folder icon", size: [1216, 670], padding: 0 });
