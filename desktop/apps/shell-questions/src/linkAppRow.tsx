// One of several apps that could open a link, to be chosen (linkQuestionDialog.tsx).
import type { FC } from "react";
import { AppIcon, Icon, Pressable } from "@rouge-kit/components";
import { check } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { LinkAppNames } from "./linkAppNames.tsx";
import type { LinkApp } from "./linkApps.ts";
import { plain } from "./plainText.ts";

//
// Props.
//

interface LinkAppRowProps {
  readonly app: LinkApp;
  readonly isChosen: boolean;
  readonly onChoose: () => void;
}

//
// Style.
//

const Layout = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-3
  px-2
  py-1.5

  rounded-md
  corner-continuous
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
  ring-inset

  ${{
    selected: "bg-accent-tint",
  }}
`;

const Picture = tiwi.view`
  shrink-0

  ${{
    disabled: "opacity-disabled",
  }}
`;

// Its place is kept in every row, so that choosing moves nothing.
const Mark = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-4
  text-primary
`;

//
// Component.
//

export const LinkAppRow: FC<LinkAppRowProps> = props => {
  const { app, isChosen, onChoose } = props;
  const { id, name, source, icon, canOpen } = app;
  const appId = plain(id);
  const appSource = plain(source);
  const heard = [
    t.string`From ${appSource}.`,
    ...(name === undefined ? [] : [t.string`Its ID is ${appId}.`]),
    ...(canOpen ? [] : [t.string`Can’t open: this copy can’t be checked.`]),
  ];

  return (
    <Layout label={plain(name ?? id)} description={heard.join(" ")} isPressed={isChosen} isDisabled={!canOpen} testID={`link-app-${id}`} $selected={isChosen} onPress={onChoose}>
      <Picture role="none" $disabled={!canOpen}><AppIcon icon={icon} size={32} /></Picture>
      <LinkAppNames app={app} />
      <Mark role="none">{isChosen ? <Icon icon={check} size={16} /> : undefined}</Mark>
    </Layout>
  );
};
