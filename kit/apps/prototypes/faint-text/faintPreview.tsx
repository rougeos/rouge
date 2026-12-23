// The Preview window for the faint text comparison (T862): the page and the zoom under the
// document's name, in the look given, over a page of a document.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, WindowContent, WindowFrame } from "@rouge-kit/components";
import type { FaintLook } from "./faint-look.ts";
import { FaintToolbar } from "./faintToolbar.tsx";

//
// Props.
//

interface FaintPreviewProps {
  readonly look: FaintLook;
}

//
// Style.
//

const Desk = tiwi(Column)`
  grow
  items-center
  pt-4
  bg-fill-2
  overflow-hidden
`;

// Paper is white in both appearances.
const Paper = tiwi(Column)`
  gap-2
  w-[320px]
  h-[240px]
  p-6
  bg-white
  shadow-md
`;

const Heading = tiwi.text`
  text-base
  font-semibold
  text-[#1a1a1a]
`;

const Paragraph = tiwi.text`
  text-xs
  text-[#1a1a1a]
  whitespace-normal
`;

//
// Component.
//

export const FaintPreview: FC<FaintPreviewProps> = props => {
  const { look } = props;
  return (
    <WindowFrame title={t`Garden plan.pdf`} layout="unified" width={620} height={190} toolbar={
      <FaintToolbar title={t`Garden plan.pdf`} subtitle={t`Page 3 of 12, 125%`} look={look} />
    }>
      <WindowContent isAlone>
        <Desk>
          <Paper>
            <Heading><Tr>Spring planting</Tr></Heading>
            <Paragraph><Tr>Sow the peas under cover in the first week of March and move them out once the nights stay above five degrees.</Tr></Paragraph>
          </Paper>
        </Desk>
      </WindowContent>
    </WindowFrame>
  );
};
