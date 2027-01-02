// The accounts that agents work under (T372; the owner, 2026-12-28: "managing which agent accounts
// are connected, just like for internet accounts"): the program, the account, and what is used of its
// limit or spent, where the provider says it (D512). A figure that is not known is said to be so. One
// that is signed out has the way back in; any other opens on its own page (agentPage.tsx).
import { useContext, type FC } from "react";
import { Button, SectionRow, SectionRows } from "@rouge-kit/components";
import type { Hue } from "./catalog.ts";
import type { AgentAccount } from "./useSystem.ts";
import { AgentViewContext } from "./agent-view.ts";
import { AreaTile } from "./areaTile.tsx";
import { agentsGlyph } from "./glyphs.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

export const AGENT_HUES: Readonly<Record<string, Hue>> = { "Claude Code": "orange", Codex: "graphite", Antigravity: "sky" };

//
// Props.
//

interface AgentAccountRowsProps {
  readonly accounts: readonly AgentAccount[];
  readonly isMarked: boolean;
  readonly testID: string;
}

//
// Component.
//

const usageOf = (a: AgentAccount) =>
  a.spent != null ? strings.agentSpent(a.spent) : a.used != null ? strings.agentUsed(a.used.percent, a.used.again) : strings.agentUsageUnknown;

export const AgentAccountRows: FC<AgentAccountRowsProps> = props => {
  const { accounts, isMarked, testID } = props;
  const open = useContext(AgentViewContext);

  return (
    <SectionRows>
      {accounts.map((a) => {
        const isOut = a.state === "signedOut";
        return (
          <SectionRow key={a.id} label={`${a.program}, ${a.name}`} detail={strings.agentDetail(a.address, isOut ? strings.signedOut : usageOf(a))}
            picture={<AreaTile icon={agentsGlyph} hue={AGENT_HUES[a.program] ?? "green"} size="medium" />} isWarning={isOut} isMarked={isMarked} testID={`${testID}-${a.id}`} onPress={isOut ? undefined : () => open(a.id)}>
            {isOut ? <Button testID={`${testID}-${a.id}-in`}>{strings.signInAgain}</Button> : null}
          </SectionRow>
        );
      })}
    </SectionRows>
  );
};
