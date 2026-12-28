import type { FC } from "react";
import { Button, Column, IconButton, JoinedButtons, Row } from "@rouge-kit/components";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { Image, type ImageSource } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ScreenshotDialogProps {
  readonly name: string;
  readonly images: readonly ImageSource[];
  readonly index: number;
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
  p-2
  rounded-[20px]
  corner-continuous
  shadow-dialog
  bg-surface-1
  dark:bg-surface-2
  border-hairline
  border-line-2
`;

const Header = tiwi(Row)`
  px-1
  pt-1
  pb-3
  gap-3
  items-center
`;

const Title = tiwi.text`
  text-primary
  font-semibold
  text-sm
  truncate
  flex-1
`;

const Count = tiwi.text`
  text-secondary
  text-sm
`;

const Picture = tiwi(Image)`
  rounded-xl
  corner-continuous
  overflow-hidden
  shrink-0
`;

//
// Component.
//

export const ScreenshotDialog: FC<ScreenshotDialogProps> = props => {
  const { name, images, index, width, height, onSelect, onClose } = props;
  const total = images.length;
  const number = index + 1;
  // The sample screenshots all have the same proportions. Leave space for the header and the scrim.
  const w = Math.floor(Math.min(784, width - 64, (height - 134) * 480 / 284));
  const h = Math.round(w * 284 / 480);
  const label = t`Screenshot ${number} of ${total}`;
  const previous = () => { if (index > 0) onSelect(index - 1); };
  const next = () => { if (number < total) onSelect(index + 1); };

  return (
    <Scrim overlay={{ modal: true, outside: false }} onDismiss={onClose}>
      <Viewer
        role="dialog"
        aria-label={t`Screenshots`}
        keys={["ArrowLeft", "ArrowRight"]}
        onKeyDown={event => event.key === "ArrowLeft" ? previous() : next()}
      >
        <Header>
          <Title>{name}</Title>
          <Count role="status" aria-label={label}>{t`${number} of ${total}`}</Count>
          <JoinedButtons label={t`Screenshots`}>
            <IconButton icon={chevronLeft} label={t`Previous screenshot`} size="large" isDisabled={index === 0} onPress={previous} />
            <IconButton icon={chevronRight} label={t`Next screenshot`} size="large" isDisabled={number === total} onPress={next} />
          </JoinedButtons>
          <Button size="large" isDefault onPress={onClose}><Tr>Done</Tr></Button>
        </Header>
        <Picture source={images[index]} label={t.string`Screenshot ${number} of ${name}`} style={{ w, h }} />
      </Viewer>
    </Scrim>
  );
};
