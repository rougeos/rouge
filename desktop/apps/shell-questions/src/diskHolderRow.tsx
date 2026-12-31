// One of those who use a disk, in the dialog that says who (diskQuestionDialog.tsx). An app has a button
// that brings it forward; a program, an environment and a person have none.
import type { FC } from "react";
import { AppIcon, Button, Icon, Row, SectionRow } from "@rouge-kit/components";
import { container, terminal, user } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import type { AppIconFile } from "@rouge-kit/system";
import { tiwi } from "@rouge-kit/style";
import { programLabel } from "./diskHolders.ts";

//
// Props.
//

interface DiskHolderRowProps {
  readonly kind: "app" | "program" | "environment" | "person";
  /** None for an environment, which has none to give yet, nor for a program of whose name nothing is seen. */
  readonly name: string | undefined;
  readonly icon?: AppIconFile;
  readonly onShow?: () => void;
}

//
// Style.
//

const Glyph = tiwi(Row)`
  size-7
  items-center
  justify-center
  text-secondary
`;

//
// Component.
//

export const DiskHolderRow: FC<DiskHolderRowProps> = props => {
  const { kind, name, icon, onShow } = props;
  let label: Text = name ?? "";
  if (kind === "program") {
    label = programLabel(name);
  } else if (kind === "environment") {
    label = t`A development environment`;
  }

  return (
    <SectionRow
      label={label}
      picture={kind === "app"
        ? <AppIcon icon={icon} size={28} />
        : <Glyph role="none"><Icon icon={kind === "person" ? user : kind === "program" ? terminal : container} size={20} /></Glyph>}
      testID={`disk-holder-${kind}`}
    >
      {onShow ? <Button label={t`Show ${name}`} onPress={onShow}>{t`Show`}</Button> : undefined}
    </SectionRow>
  );
};
