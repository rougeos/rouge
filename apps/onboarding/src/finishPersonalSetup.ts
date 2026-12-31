import type { Accounts, AccountsService, OwnAccount } from "@rouge-kit/system";

export type PersonalSetupResult = "done" | "changed" | "refused" | "unknown";

// The controller keeps accounts.list watched and calls this on Finish after
// every appearance choice has been saved. Only the account can end setup.
export async function finishPersonalSetup(
  own: OwnAccount,
  accounts: Pick<Accounts, "read">,
  service: Pick<AccountsService, "change">,
  signal: AbortSignal,
): Promise<PersonalSetupResult> {
  if (signal.aborted) {
    return "unknown";
  }
  const before = await accounts.read().catch(() => undefined);
  if (signal.aborted || before?.kind !== "value") {
    return "unknown";
  }
  const row = before.value.own;
  if (row.id !== own.id || !row.isSignedIn || !own.isSignedIn) {
    return "changed";
  }
  if (row.isPersonalSetupDue === false) {
    const wasFinished = !own.isPersonalSetupDue && row.revision === own.revision;
    return wasFinished || row.revision > own.revision ? "done" : "unknown";
  }
  if (row.revision !== own.revision || !own.isPersonalSetupDue) {
    return "changed";
  }
  // Permission can change without a new revision.
  if (!own.may.includes("change") || !row.may.includes("change")) {
    return "refused";
  }

  const answer = await service.change({ revision: row.revision, isPersonalSetupDue: false }, { signal }).catch(() => undefined);
  if (signal.aborted) {
    return "unknown";
  }
  const after = await accounts.read().catch(() => undefined);
  if (signal.aborted || after?.kind !== "value") {
    return "unknown";
  }
  const latest = after.value.own;
  if (latest.id !== row.id || !latest.isSignedIn || latest.revision < row.revision) {
    return "unknown";
  }
  // A later change may already be visible. A lost reply is never retried here.
  if (latest.isPersonalSetupDue === false && latest.revision > row.revision
    && (answer?.kind !== "done" || latest.revision >= answer.revision)) {
    return "done";
  }
  if (answer?.kind === "refused") {
    return answer.reason === "changed" ? "changed" : "refused";
  }
  return "unknown";
}
