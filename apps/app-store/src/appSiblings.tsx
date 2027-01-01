import type { FC } from "react";
import { AppIcon, Section, SectionRow } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { Listing } from "./useMarket.ts";

//
// Props.
//

interface AppSiblingsProps {
  readonly publisher: string;
  /** The publisher's other apps, at least one. */
  readonly apps: readonly Listing[];
  readonly onSelect: (app: Listing) => void;
  readonly onPublisher: (name: string) => void;
}

//
// Component.
//

const SHOWN = 3;

export const AppSiblings: FC<AppSiblingsProps> = props => {
  const { publisher, apps, onSelect, onPublisher } = props;

  return (
    <Section title={t`More by ${publisher}`} testID="app-siblings">
      {apps.slice(0, SHOWN).map(app => (
        <SectionRow key={app.id} label={app.name} detail={app.summary} picture={<AppIcon icon={app.icon} size={36} />}
          testID={`app-sibling-${app.id}`} onPress={() => onSelect(app)} />
      ))}
      {apps.length > SHOWN && <SectionRow label={t`Show All`} spokenLabel={t`All apps by ${publisher}`} onPress={() => onPublisher(publisher)} />}
    </Section>
  );
};
