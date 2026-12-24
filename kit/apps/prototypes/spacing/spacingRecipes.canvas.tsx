// Where to use which space, on one page (T454): sixteen places, one value each, drawn from the
// proposed side of the review. A designing agent finds its place here and takes the value; the same
// table, with the names to write, is kit/docs/spacing.md.
import { entry } from "@rouge-kit/canvas";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Button, Checkbox, Column, IconButton, Row, Shortcut, TextInput } from "@rouge-kit/components";
import { chevronLeft, chevronRight, folderPlus, share } from "@rouge-kit/icons";
import { CopyList } from "./copyList.tsx";
import { CopyMenu } from "./copyMenu.tsx";
import { CopyTooltip } from "./copyTooltip.tsx";
import { Marked } from "./marked.tsx";
import { MarkedButton } from "./markedButton.tsx";
import { SideContext, SpacesShownContext } from "./measures.ts";
import { RecipeCard } from "./recipeCard.tsx";
import { RecipeEdge } from "./recipeEdge.tsx";
import { SpaceMark } from "./spaceMark.tsx";

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
`;

const Cards = tiwi(Row)`
  flex-wrap
  gap-4
`;

const Sizes = tiwi(Row)`
  items-center
  gap-4
`;

const Beside = tiwi(Row)`
  items-center
  gap-2
`;

const Joined = tiwi(Row)`
  gap-1
`;

const Fields = tiwi(Column)`
  relative
  gap-3
  w-[200px]
`;

const Labeled = tiwi(Column)`
  relative
  gap-1
  w-[120px]
`;

const LabelText = tiwi.text`
  text-xs
  text-secondary
`;

const Labels = tiwi(Row)`
  items-end
  gap-6
`;

const Groups = tiwi(Column)`
  relative
  gap-6
  w-[200px]
`;

const Group = tiwi(Row)`
  items-center
  h-8
  px-3
  rounded-lg
  bg-fill-1
`;

const Bar = tiwi(Row)`
  relative
  items-center
  gap-2
  h-11
  px-2
  bg-chrome
  rounded-lg
`;

const ListBox = tiwi(Column)`
  w-[236px]
`;

const Tag = tiwi(Row)`
  relative
  items-center
  h-4
  px-1
  rounded-full
  corner-continuous
  bg-accent
`;

const TagText = tiwi.text`
  text-[11px]
  leading-[14px]
  font-medium
  text-accent-ink
`;

const Foot = tiwi.text`
  text-xs
  text-secondary
`;

//
// Entry.
//

export const Recipes = entry("Spacing: the recipes", () => (
  <SpacesShownContext.Provider value="plain">
    <SideContext.Provider value="proposed">
      <Page>
        <Cards>
          <RecipeCard place={t`Inside a control`} value="6, 8, 10" why={t`By its size: small, regular, large. Its height does the top and bottom.`}>
            <Sizes><MarkedButton size="small" /><MarkedButton size="regular" /><MarkedButton size="large" /></Sizes>
          </RecipeCard>
          <RecipeCard place={t`An icon to its label`} value="6" why={t`Close enough to read as one thing. After a picture of 32 pt or more: 8.`}>
            <Sizes>
              <MarkedButton size="regular" />
              <Marked>
                <Checkbox isInitiallyChecked>Include comments</Checkbox>
                <SpaceMark value={6} left={14} top={0} width={6} height={24} number="below" />
              </Marked>
            </Sizes>
          </RecipeCard>
          <RecipeCard place={t`Controls that belong together`} value="4" why={t`Half the space to the others: Back and Forward, one group.`}>
            <Joined>
              <IconButton icon={chevronLeft} label={t`Back`} />
              <Marked>
                <IconButton icon={chevronRight} label={t`Forward`} />
                <SpaceMark value={4} left={-4} top={0} width={4} height={24} number="below" />
              </Marked>
            </Joined>
          </RecipeCard>
          <RecipeCard place={t`Controls side by side`} value="8" why={t`macOS's space between two controls. Buttons, groups, a bar's items.`}>
            <Beside>
              <Button>Cancel</Button>
              <Marked>
                <Button variant="primary">Save</Button>
                <SpaceMark value={8} left={-8} top={0} width={8} height={24} number="below" />
              </Marked>
            </Beside>
          </RecipeCard>

          <RecipeCard place={t`A label to its field`} value="4, 8" why={t`Above its field 4, because they belong together; beside it 8.`}>
            <Labels>
              <Labeled>
                <LabelText><Tr>Name</Tr></LabelText>
                <TextInput label={t`Name`} />
                <SpaceMark value={4} left={0} top={16} right={0} height={4} number="end" />
              </Labeled>
              <Beside>
                <LabelText><Tr>Size</Tr></LabelText>
                <Marked>
                  <Button>Large</Button>
                  <SpaceMark value={8} left={-8} top={0} width={8} height={24} number="below" />
                </Marked>
              </Beside>
            </Labels>
          </RecipeCard>
          <RecipeCard place={t`Fields, and the parts of a panel`} value="12" why={t`One under another. More than a label to its field, so each pair stays a pair.`}>
            <Fields>
              <TextInput label={t`Name`} defaultValue="Quarterly Report" />
              <TextInput label={t`Author`} defaultValue="Finance" />
              <SpaceMark value={12} left={0} top={24} right={0} height={12} number="end" />
            </Fields>
          </RecipeCard>
          <RecipeCard place={t`Groups on a page`} value="24" why={t`Twice the space inside a group, so a page reads as blocks.`}>
            <Groups>
              <Group><LabelText><Tr>Appearance</Tr></LabelText></Group>
              <Group><LabelText><Tr>Accent color</Tr></LabelText></Group>
              <SpaceMark value={24} left={0} top={32} right={0} height={24} number="end" />
            </Groups>
          </RecipeCard>
          <RecipeCard place={t`A row, and a list's ends`} value="10, 6, 4" why={t`10 outside the selection, 6 inside: icons at 16, names at 38. As tall as a control. Ends 4.`}>
            <ListBox><CopyList /></ListBox>
          </RecipeCard>

          <RecipeCard place={t`A bar of controls`} value="8" why={t`The same on every side and between the items: a toolbar, a header.`}>
            <Bar>
              <IconButton size="large" icon={folderPlus} label={t`New Folder`} />
              <Marked>
                <IconButton size="large" icon={share} label={t`Share`} />
                <SpaceMark value={8} left={-8} top={0} width={8} height={28} number="below" />
              </Marked>
              <SpaceMark value={8} left={0} top={0} right={0} height={8} number="end" />
              <SpaceMark value={8} left={0} bottom={0} right={0} height={8} number="end" />
              <SpaceMark value={8} left={0} top={0} bottom={0} width={8} number="below" />
              <SpaceMark value={8} right={0} top={0} bottom={0} width={8} number="below" />
            </Bar>
          </RecipeCard>
          <RecipeCard place={t`A panel or a card`} value="12" why={t`A popover, a card, a floating panel. The same on every side.`}>
            <RecipeEdge sides={12} ends={12} text={t`Shown to everyone who opens the folder.`} />
          </RecipeCard>
          <RecipeCard place={t`A dialog`} value="16" why={t`Less than a page: it has an edge and a shadow of its own around it.`}>
            <RecipeEdge sides={16} ends={16} text={t`“Quarterly Report” will be saved as a copy.`} />
          </RecipeCard>
          <RecipeCard place={t`A page`} value="20" why={t`A window's whole width, such as Settings: macOS's space from its edge.`}>
            <RecipeEdge sides={20} ends={20} text={t`Dark appearance follows the time of day.`} />
          </RecipeCard>
          <RecipeCard place={t`A box of text`} value="12, 8" why={t`Sides 12, top and bottom 8: a line of text brings room of its own above and below.`}>
            <RecipeEdge sides={12} ends={8} text={t`This folder is shared. Changes are seen at once.`} />
          </RecipeCard>

          <RecipeCard place={t`A menu`} value="4, 10, 9" why={t`Settled in its own round: 4 around the rows, 10 inside them, 9 after an icon.`}>
            <CopyMenu />
          </RecipeCard>
          <RecipeCard place={t`A popup to what opened it`} value="2" why={t`A menu, a popover, a tooltip: near enough to show where it came from.`}>
            <CopyTooltip />
          </RecipeCard>
          <RecipeCard place={t`A count, a tag, a key cap`} value="4" why={t`At its sides, 16 pt tall. It stands 8 after the text before it.`}>
            <Sizes>
              <Tag>
                <TagText>12</TagText>
                <SpaceMark value={4} left={0} top={0} width={4} height={16} number="below" />
                <SpaceMark value={4} right={0} top={0} width={4} height={16} number="below" />
              </Tag>
              <Shortcut shortcut="Mod+S" />
            </Sizes>
          </RecipeCard>
        </Cards>
        <Foot><Tr>A place that is not here takes the nearest one that is. No other number: 2, 4, 6, 8, 10, 12, 16, 20 and 24 draw everything on this page, but for the menu's 9.</Tr></Foot>
      </Page>
    </SideContext.Provider>
  </SpacesShownContext.Provider>
), { group: "Foundations/Spacing", size: [1312, 1072], background: "sunken", padding: 24 });
