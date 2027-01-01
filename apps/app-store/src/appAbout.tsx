import { useState, type FC } from "react";
import { Section, SectionPart, SectionRow } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { AppText } from "./appText.tsx";

//
// Props.
//

interface AppAboutProps {
  readonly description: string;
}

//
// Component.
//

/** Whole paragraphs are shown until there are this many letters: nothing is cut in a sentence. */
const SHORT = 300;
/** A rest shorter than this is shown too, and there is nothing to open. */
const REST = 160;

function beginningOf(text: string) {
  const parts = text.split("\n\n");
  let length = 0;
  const count = parts.findIndex(part => (length += part.length) >= SHORT) + 1;
  const beginning = parts.slice(0, count || parts.length).join("\n\n");
  return text.length - beginning.length < REST ? text : beginning;
}

export const AppAbout: FC<AppAboutProps> = props => {
  const { description } = props;
  const [isOpen, setOpen] = useState(false);
  const beginning = beginningOf(description);

  return (
    <Section title={t`About`} testID="app-about">
      <SectionPart><AppText text={isOpen ? description : beginning} /></SectionPart>
      {beginning !== description && (
        <SectionRow isAction label={isOpen ? t`Show Less` : t`Show More`} spokenLabel={isOpen ? t`Show less about this app` : t`Show more about this app`}
          testID="app-about-more" onPress={() => setOpen(!isOpen)} />
      )}
    </Section>
  );
};
