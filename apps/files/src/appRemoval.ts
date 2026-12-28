import { installationsOf, type InstalledApp, type InstalledApps, type ServiceResult } from "@rouge-kit/system";

// The selected Files entry with facts from Kit's installed apps list. Until
// the platform supplies installation evidence, neither choice is available.
export interface RemovalSelection extends Pick<InstalledApp, "id" | "source" | "place" | "isInImage"
  | "installation" | "otherBranches"> {
  readonly isInstalled: boolean;
  readonly isSystemApp: boolean;
  readonly publisher?: string;
  readonly hasData?: boolean;
}

export interface RemovalTarget {
  readonly id: string;
  readonly source: string;
  readonly place: "account";
  readonly installations: readonly string[];
}

type Choice = "keep" | "delete";
type RemovalChoices = "keepOnly" | "keepOrDelete";
export type RemovalReply = "completed" | "alreadyAbsent" | "changed" | "refused" | "unknown";
type Send = (target: RemovalTarget, choice: Choice) => Promise<RemovalReply>;

// Inject one owner into all Files windows. The sender must follow a receipt
// through reconciliation, even when the initiating window has gone away.
export function removalSession(
  choices: RemovalChoices,
  read: (signal: AbortSignal) => Promise<ServiceResult<InstalledApps>>,
  sendAndReconcile: Send,
) {
  type Evidence = { order: number; target: ReturnType<typeof candidate> };
  let order = 0;
  const pending = new Set<string>();
  const visits = new Set<(id: string, evidence?: Evidence) => void>();

  async function send(target: RemovalTarget, choice: Choice): Promise<RemovalReply> {
    if (pending.has(target.id)) return "refused";
    pending.add(target.id);
    try {
      for (const invalidate of visits) invalidate(target.id);
      return await sendAndReconcile(target, choice);
    } finally {
      pending.delete(target.id);
    }
  }

  function select(id: string) {
    const model = appRemoval(choices, send);
    let reading: AbortController | undefined;

    // Keep a later reading even if the window that supplied it has closed.
    let latest: Evidence | undefined;
    function invalidate(changed: string, evidence?: Evidence) {
      if (changed !== id) return;
      if (evidence) {
        if (!sameTarget(latest?.target, evidence.target)) model.observe(undefined);
        latest = evidence;
        return;
      }
      model.observe(undefined);
      reading?.abort();
      reading = undefined;
    }

    function retire() {
      visits.delete(invalidate);
      invalidate(id);
    }

    async function request() {
      if (!visits.has(invalidate) || pending.has(id) || reading) return;
      const controller = new AbortController();
      reading = controller;
      const ticket = ++order;
      let result: ServiceResult<InstalledApps>;
      try {
        result = await read(controller.signal);
      } catch {
        if (!controller.signal.aborted) model.observe(undefined);
        return;
      } finally {
        if (reading === controller) reading = undefined;
      }
      if (controller.signal.aborted) return;
      if (result.kind !== "done") {
        model.observe(undefined);
        return;
      }
      const app = result.value.apps.find(item => item.id === id);
      const row = app && { ...app, isInstalled: true, isSystemApp: false };
      const target = candidate(row);
      // Request order protects a later question. Only the sender's fresh
      // List and the service can verify what remains installed.
      if (latest && latest.order > ticket) {
        if (!sameTarget(latest.target, target)) return;
      } else {
        const evidence = { order: ticket, target };
        for (const visit of visits) visit(id, evidence);
      }
      model.beginList()(row);
      return model.ask();
    }

    visits.add(invalidate);
    return { id, retire, request };
  }

  return { select };
}

// A recipient must compare this target with all current installations at
// delivery. A reinstall can happen entirely between two readings in Files.
export function appRemoval(choices: RemovalChoices, send: Send) {
  const supportsDeletion = choices === "keepOrDelete";
  let selected: ReturnType<typeof candidate>;
  let close: (() => void) | undefined;
  let waiting: "reply" | "list" | undefined;
  let read = 0;

  // Observe every selection and inventory change, including disappearance.
  function observe(row: RemovalSelection | undefined) {
    const next = candidate(row);
    if (!sameTarget(selected, next)) {
      read++;
      close?.();
    }
    selected = next;
  }

  // Only a successful List started after the reply can re-enable the action.
  // Pass the current selection in that list, even if it is now empty.
  function beginList() {
    const ticket = ++read;
    return (next: RemovalSelection | undefined) => {
      if (ticket === read && waiting !== "reply") {
        read++;
        waiting = undefined;
        observe(next);
      }
    };
  }

  function ask() {
    if (waiting || close || !selected) {
      return;
    }
    const { id, source, place, installations, hasData } = selected;
    const target = { id, source, place, installations };
    const canDeleteData = supportsDeletion && hasData !== false;

    function cancel() {
      if (close === cancel) {
        close = undefined;
      }
    }

    async function confirm(choice: Choice): Promise<RemovalReply | "closed" | "choose"> {
      if (close !== cancel) {
        return "closed";
      }
      if (choice === "delete" && !supportsDeletion) {
        cancel();
        return "refused";
      }
      if (choice !== "keep" && !(choice === "delete" && canDeleteData)) {
        return "choose";
      }
      cancel();
      waiting = "reply";
      try {
        return await send(target, choice);
      } catch {
        return "unknown";
      } finally {
        read++;
        waiting = "list";
      }
    }

    close = cancel;
    return { defaultChoice: "keep" as const, canDeleteData, get isOpen() { return close === cancel; }, cancel, confirm };
  }

  return { observe, beginList, ask };
}

function sameTarget(a: ReturnType<typeof candidate>, b: ReturnType<typeof candidate>) {
  return a !== undefined && b !== undefined && a.id === b.id && a.source === b.source
    && a.publisher === b.publisher && a.hasData === b.hasData
    && a.installations.length === b.installations.length
    && a.installations.every((id, index) => id === b.installations[index]);
}

// Snapshot the whole set. List order, size, display date and build are not identity.
function candidate(row: RemovalSelection | undefined) {
  if (!row || !row.id || !row.source || row.place !== "account" || row.isInImage !== false
    || row.isSystemApp !== false || row.isInstalled !== true || !row.installation || !row.otherBranches
    || "reason" in row.installation) {
    return;
  }
  const ids = installationsOf(row);
  if (!ids || ids.some(id => typeof id !== "string" || !id)) {
    return;
  }
  const { id, source, place, publisher, hasData } = row;
  return { id, source, place, publisher, hasData, installations: [...ids].sort() } as const;
}
