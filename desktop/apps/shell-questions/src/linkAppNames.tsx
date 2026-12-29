// Who an app is, in the question about its link: its name, where it is from and its id, which are
// always seen. An app with no name of its own has its id in the name's place.
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { LinkApp } from "./linkApps.ts";
import { plain } from "./plainText.ts";

//
// Props.
//

interface LinkAppNamesProps {
  readonly app: LinkApp;
}

//
// Style.
//

const Layout = tiwi(Column)`
  flex-1
  min-w-0
`;

// An app that cannot be chosen is faded here; why it cannot is not.
const Name = tiwi.text`
  text-xs
  font-semibold
  truncate-fade

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Fact = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate-fade
`;

// An id keeps both its ends: the middle is what is cut.
const Id = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate-middle
`;

const IdName = tiwi.text`
  text-xs
  font-semibold
  truncate-middle

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Reason = tiwi.text`
  text-[12px]
  leading-[16px]
  text-primary
  whitespace-normal
`;

//
// Component.
//

export const LinkAppNames: FC<LinkAppNamesProps> = props => {
  const { app } = props;
  const { id, name, source, canOpen } = app;
  const appId = plain(id);
  const appSource = plain(source);

  return (
    <Layout role="group">
      {name === undefined ? <IdName $disabled={!canOpen}>{appId}</IdName> : <Name $disabled={!canOpen}>{plain(name)}</Name>}
      <Fact><Tr>From {appSource}</Tr></Fact>
      {name === undefined || name === id ? undefined : <Id>{appId}</Id>}
      {canOpen ? undefined : <Reason><Tr>Can’t open: this copy can’t be checked.</Tr></Reason>}
    </Layout>
  );
};
