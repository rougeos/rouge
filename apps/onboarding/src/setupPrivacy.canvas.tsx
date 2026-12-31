import { useState, type FC } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { Column } from "@rouge-kit/components";
import { GoldBackground } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { confirmPrivacy, privacyDraft, type PrivacyAnswers } from "./privacyAnswers.ts";
import { SetupPrivacy } from "./setupPrivacy.tsx";

//
// Constants.
//

const STAGE = { group: "Apps/Onboarding", size: [1080, 680], padding: 0, moving: true } as const;

//
// Props.
//

interface PrivacyExampleProps {
  readonly saved?: PrivacyAnswers;
  readonly isLarge?: boolean;
}

//
// Style.
//

const Screen = tiwi(Column)`
  w-[1080px]
  h-[680px]
  overflow-hidden
  bg-black
`;

const Center = tiwi(Column)`
  absolute
  inset-0
  items-center
  justify-center
`;

//
// Component.
//

const PrivacyExample: FC<PrivacyExampleProps> = props => {
  const { saved, isLarge = false } = props;
  const [confirmed, setConfirmed] = useState(saved);
  const [draft, setDraft] = useState(() => privacyDraft(saved));

  return (
    <Screen role="none">
      <GoldBackground w={1080} h={680} color="#f0b100" speed={1} density="medium" light="shafts"
        isFrozen={isSnapshot()} veil={0.2} cornerRadius={16} />
      <Center role="none">
        <SetupPrivacy value={draft} isLarge={isLarge} isStrong={false} onChange={setDraft}
          onBack={() => setDraft(privacyDraft(confirmed))} onContinue={() => {
            const next = confirmPrivacy(draft);
            if (next) {
              setConfirmed(next);
            }
          }} />
      </Center>
    </Screen>
  );
};

export const Privacy = entry("Privacy", () => <PrivacyExample />, STAGE);
export const Manual = entry("Privacy with a city", () => (
  <PrivacyExample isLarge saved={{ hasLocation: false, sharesUsage: false, sharesErrors: false, place: { id: 1, label: "Montréal" } }} />
), STAGE);
