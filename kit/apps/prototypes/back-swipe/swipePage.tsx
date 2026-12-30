// One page of the window (backSwipeWindow.tsx): a row of cards that scrolls sideways, over folders
// that open the next page. The page itself scrolls up and down.
import type { FC } from "react";
import { Tr } from "@rouge-kit/intl";
import { chevronRight, folder } from "@rouge-kit/icons";
import { Column, Icon, Pressable, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { Place } from "./places.ts";

//
// Constants.
//

const CARDS = Array.from({ length: 12 }, (_, i) => i + 1);

//
// Props.
//

interface SwipePageProps {
  readonly place: Place;
  /** Names its elements apart from another page's. */
  readonly testID: string;
  readonly onOpen: () => void;
}

//
// Style.
//

const Page = tiwi.scroll`
  w-full
  h-full
  bg-window-content
`;

const Content = tiwi(Column)`
  shrink-0
  gap-3
  py-4
`;

const Heading = tiwi.text`
  px-4
  text-xs
  font-medium
  text-secondary
`;

const Strip = tiwi.scroll`
  h-[104px]
  shrink-0
`;

const Cards = tiwi(Row)`
  shrink-0
  gap-3
  px-4
`;

const Card = tiwi.view`
  flex
  flex-col
  justify-end
  w-[136px]
  h-[96px]
  shrink-0
  p-2.5
  rounded-lg
  corner-continuous

  ${{
    tint: {
      sky: "bg-sky-200 dark:bg-sky-900",
      emerald: "bg-emerald-200 dark:bg-emerald-900",
      amber: "bg-amber-200 dark:bg-amber-900",
      rose: "bg-rose-200 dark:bg-rose-900",
      violet: "bg-violet-200 dark:bg-violet-900",
    },
  }}
`;

const CardText = tiwi.text`
  text-xs
  font-medium
  text-primary
`;

const Folders = tiwi(Column)`
  px-2
`;

const Folder = tiwi(Pressable)`
  flex
  flex-row
  items-center
  gap-2
  h-8
  px-2
  rounded-md
  corner-continuous
  text-secondary
  active:bg-fill-3
`;

const FolderName = tiwi.text`
  grow
  text-sm
  text-primary
`;

//
// Component.
//

export const SwipePage: FC<SwipePageProps> = props => {
  const { place, testID, onOpen } = props;

  return (
    <Page testID={testID}>
      <Content>
        <Heading><Tr>Recent (this row scrolls sideways)</Tr></Heading>
        <Strip horizontal scrollBar={false} testID={`${testID}-strip`}>
          <Cards>
            {CARDS.map(n => (
              <Card key={n} $tint={place.tint}>
                <CardText>{`${place.name} ${n}`}</CardText>
              </Card>
            ))}
          </Cards>
        </Strip>
        <Heading><Tr>Folders</Tr></Heading>
        <Folders>
          {place.folders.map(name => (
            <Folder key={name} label={name} onPress={onOpen}>
              <Icon icon={folder} size={16} />
              <FolderName>{name}</FolderName>
              <Icon icon={chevronRight} size={14} />
            </Folder>
          ))}
        </Folders>
      </Content>
    </Page>
  );
};
