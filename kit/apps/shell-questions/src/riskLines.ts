// What there is to warn of, a sentence each, as the card draws them (riskWarning.tsx) and as it is heard
// (questionCard.tsx). A word that is not known is warned of in general.
import { t, type Text } from "@rouge-kit/intl";

export interface RiskLine {
  readonly kind: "maker" | "source" | "other";
  readonly text: Text;
}

/** `isAlone`: one thing asked alone, and not the start of an app. */
export function riskLines(risks: readonly string[], isAlone: boolean): readonly RiskLine[] {
  const hasOther = risks.some((risk) => risk !== "maker-not-confirmed" && risk !== "unknown-source");
  return [
    ...(risks.includes("maker-not-confirmed") ? [{ kind: "maker", text: t`The publisher of this app isn’t confirmed.` } as const] : []),
    ...(risks.includes("unknown-source") ? [{ kind: "source", text: t`Where this app comes from isn’t known.` } as const] : []),
    ...(hasOther ? [{ kind: "other", text: isAlone ? t`Allow this only if you trust the app.` : t`Open this app only if you trust it.` } as const] : []),
  ];
}
