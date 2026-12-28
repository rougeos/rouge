// The folders in every accent (T1907): in the dock over a gray wallpaper, and in Files' list at rest and
// selected. The yellow is ours; the others try the rule on other hues.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { ACCENTS, ACCENT_IDS, KINDS, type Accent } from "./folder-choices.ts";
import type { MarkLook } from "./folder-drawing.ts";
import { FolderDock } from "./folderDock.tsx";
import { FolderPicture } from "./folderPicture.tsx";

//
// Props.
//

interface FolderAccentsProps {
  readonly mark: MarkLook;
}

interface SmallRowProps extends FolderAccentsProps {
  readonly accent: Accent;
  readonly isSelected: boolean;
}

//
// Style.
//

const Table = tiwi(Column)`
  gap-2
`;

const Line = tiwi(Row)`
  items-center
  gap-6
`;

const Name = tiwi.text`
  w-14
  text-sm
`;

const Rows = tiwi(Column)`
  gap-2
`;

const Small = tiwi(Row)`
  h-6
  px-2
  gap-3
  items-center
  rounded-md
`;

const Large = tiwi(Row)`
  gap-4
`;

//
// Component.
//

const SmallRow: FC<SmallRowProps> = props => {
  const { mark, accent, isSelected } = props;
  return (
    <Small style={isSelected ? { fill: { l: accent.l, d: accent.d } } : {}}>
      {KINDS.map(kind => <FolderPicture key={kind} kind={kind} mark={mark} accent={accent.l} isSelected={isSelected} size={16} />)}
    </Small>
  );
};

export const FolderAccents: FC<FolderAccentsProps> = props => {
  const { mark } = props;
  return (
    <Table>
      {ACCENT_IDS.map(id => {
        const accent = ACCENTS[id];
        return (
          <Line key={id}>
            <Name>{accent.name}</Name>
            <FolderDock mark={mark} accent={accent.l} wallpaper="gray" />
            <Rows>
              <SmallRow mark={mark} accent={accent} isSelected={false} />
              <SmallRow mark={mark} accent={accent} isSelected />
            </Rows>
            <Large>{KINDS.map(kind => <FolderPicture key={kind} kind={kind} mark={mark} accent={accent.l} size={96} />)}</Large>
          </Line>
        );
      })}
    </Table>
  );
};
