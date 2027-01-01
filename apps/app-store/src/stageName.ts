import { t } from "@rouge-kit/intl";
import type { Stage } from "./useMarket.ts";

/** What a job is doing, in the words that a page and a row show. */
export function stageName(stage: Stage) {
  return stage === "removing" ? t`Removing…`
    : stage === "installing" ? t`Installing…`
    : stage === "downloading" ? t`Downloading…`
    : stage === "preparing" ? t`Preparing…`
    : t`Waiting…`;
}
