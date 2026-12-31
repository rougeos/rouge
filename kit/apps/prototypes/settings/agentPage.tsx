// One agent's page, a step in from the list of accounts (owner, 2026-12-31: "more details on each
// agent when clicking on one"): what it spent or used of its plan this month, its own limit, and the
// account itself. What a limit does is what the list's page says of the shared one. The limits are a
// proposal: nothing of them is built.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Section, SectionRow, Select } from "@rouge-kit/components";
import { AGENT_HUES } from "./agentAccountRows.tsx";
import { AreaTile } from "./areaTile.tsx";
import { agentsGlyph } from "./glyphs.ts";
import { strings } from "./strings.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { useSystem } from "./useSystem.ts";

//
// Constants.
//

const LIMITS = ["No Limit", "$20 a Month", "$40 a Month"] as const;

//
// Props.
//

interface AgentPageProps {
  readonly accountId: string;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-6
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-3
  pb-8
`;

//
// Component.
//

export const AgentPage: FC<AgentPageProps> = props => {
  const { accountId, values, testID, onChange } = props;
  const account = useSystem().agentAccounts.find((a) => a.id === accountId)!;
  const name = `${account.program}, ${account.name}`;
  const isPlan = account.used != null;
  const limitKey = `agents.limit.${account.id}`;
  const stopKey = `agents.stopAt.${account.id}`;
  const options = isPlan ? strings.agentPlanStops : LIMITS;
  const key = isPlan ? stopKey : limitKey;
  const chosen = String(values.get(key) ?? (isPlan ? options[0] : account.id === "claude-work" ? "$40 a Month" : options[0]));
  const label = isPlan ? strings.agentStopAt : strings.agentLimit;

  return (
    <Layout role="group" aria-label={name} testID={testID}>
      <Section testID={`${testID}-card`}>
        <SectionRow label={name} detail={account.address} picture={<AreaTile icon={agentsGlyph} hue={AGENT_HUES[account.program] ?? "green"} size="large" />} testID={`${testID}-card-row`} />
      </Section>
      <Section title={isPlan ? strings.agentUsageTitle : strings.agentMonthTitle} note={strings.agentStops} testID={`${testID}-month`}>
        {account.used != null ? (
          <SectionRow label={strings.agentPlan} detail={strings.planAgain(account.used.again)} value={strings.percent(account.used.percent)} testID={`${testID}-used`} />
        ) : (
          <SectionRow label={strings.agentSpentLabel} value={account.spent ?? strings.agentUsageUnknown} testID={`${testID}-spent`} />
        )}
        <SectionRow label={label} isLabelOfControl testID={`${testID}-limit`}>
          <Select label={label} options={options.map((o) => ({ value: o, label: o }))} value={chosen} testID={`${testID}-limit-select`} onChange={(v) => onChange(key, v)} />
        </SectionRow>
      </Section>
      <Section title={strings.agentAccountTitle} testID={`${testID}-account`}>
        <SectionRow label={strings.agentBilling} value={isPlan ? strings.agentByPlan : strings.agentByUse} testID={`${testID}-billing`} />
        <SectionRow label={strings.signedIn} testID={`${testID}-sign-out`}>
          <Button testID={`${testID}-sign-out-button`}>{strings.signOut}</Button>
        </SectionRow>
      </Section>
    </Layout>
  );
};
