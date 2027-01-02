import type { FC } from "react";
import { Button, Column, IconButton, JoinedButtons, Row } from "@rouge-kit/components";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppPicture } from "./appDetails.ts";

//
// Props.
//

interface PictureDialogProps {
  readonly name: string;
  readonly pictures: readonly AppPicture[];
  readonly index: number;
  /** Of the window. */
  readonly width: number;
  readonly height: number;
  readonly onSelect: (index: number) => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Scrim = tiwi(Column)`
  absolute
  inset-0
  items-center
  justify-center
  bg-scrim
`;

const Viewer = tiwi(Column)`
  gap-2
  p-2
  rounded-[20px]
  corner-continuous
  shadow-dialog
  bg-surface-1
  dark:bg-surface-2
  border-hairline
  border-line-2
`;

// Every picture has the same place: the buttons stay under the pointer from one to the next.
const Stage = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  rounded-xl
  corner-continuous
  overflow-hidden
  bg-fill-1
`;

const Picture = tiwi(Image)`
  shrink-0
`;

const Footer = tiwi(Row)`
  items-center
  gap-controls
  ps-1
`;

const Caption = tiwi.text`
  flex-1
  text-xs
  text-primary
  truncate
`;

const Count = tiwi.text`
  text-xs
  text-secondary
  tabular-nums
`;

//
// Component.
//

/** What the dialog has besides its picture, and the room that it leaves at the window's edges. */
const FRAME = { across: 80, down: 100 } as const;

/** One picture of an app as large as the window lets it be, with the others a press away. */
export const PictureDialog: FC<PictureDialogProps> = props => {
  const { name, pictures, index, width, height, onSelect, onClose } = props;
  const total = pictures.length;
  const number = index + 1;
  const { source, caption, ...picture } = pictures[index]!;
  const w = Math.round(Math.min(width - FRAME.across, (height - FRAME.down) * 1.6));
  const h = Math.round(w / 1.6);
  const scale = Math.min(w / picture.width, h / picture.height);
  const place = t`Picture ${number} of ${total}`;
  const previous = () => { if (index > 0) onSelect(index - 1); };
  const next = () => { if (number < total) onSelect(index + 1); };

  return (
    <Scrim overlay={{ modal: true, outside: false }} onDismiss={onClose}>
      <Viewer role="dialog" aria-label={t`Pictures of ${name}`} testID="app-picture-dialog" keys={["ArrowLeft", "ArrowRight"]}
        onKeyDown={event => event.key === "ArrowLeft" ? previous() : next()}>
        <Stage role="none" style={{ w, h }}>
          <Picture source={source} label={(caption ?? place).toString()}
            style={{ w: Math.round(picture.width * scale), h: Math.round(picture.height * scale) }} />
        </Stage>
        <Footer>
          <Caption>{caption ?? name}</Caption>
          {total > 1 && <Count role="status" aria-label={place}>{t`${number} of ${total}`}</Count>}
          {total > 1 && (
            <JoinedButtons label={t`Pictures`}>
              <IconButton icon={chevronLeft} label={t`Previous picture`} size="large" isDisabled={index === 0} onPress={previous} />
              <IconButton icon={chevronRight} label={t`Next picture`} size="large" isDisabled={number === total} onPress={next} />
            </JoinedButtons>
          )}
          <Button size="large" isDefault testID="app-picture-done" onPress={onClose}><Tr>Done</Tr></Button>
        </Footer>
      </Viewer>
    </Scrim>
  );
};
