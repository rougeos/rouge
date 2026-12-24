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
export type RemovalReply = "completed" | "alreadyAbsent" | "changed" | "refused" | "unknown";
type Send = (target: RemovalTarget, choice: Choice) => Promise<RemovalReply>;

// Inject one owner into all Files windows. The sender must follow a receipt
// through reconciliation, even when the initiating window has gone away.
export function removalSession(
  read: (signal: AbortSignal) => Promise<ServiceResult<InstalledApps>>,
  sendAndReconcile: Send,
) {
  const pending = new Set<string>();
  const visits = new Set<(id: string) => void>();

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
    const model = appRemoval(send);
    let reading: AbortController | undefined;

    function invalidate(changed: string) {
      if (changed !== id) return;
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
      const accept = model.beginList();
      let result: ServiceResult<InstalledApps>;
      try {
        result = await read(controller.signal);
      } catch {
        accept(undefined);
        return;
      } finally {
        if (reading === controller) reading = undefined;
      }
      if (controller.signal.aborted) return;
      const app = result.kind === "done" && result.value.apps.find(item => item.id === id);
      accept(app ? { ...app, isInstalled: true, isSystemApp: false } : undefined);
      return model.ask();
    }

    visits.add(invalidate);
    return { id, retire, request };
  }

  return { select };
}

// A recipient must compare this target with all current installations at
// delivery. A reinstall can happen entirely between two readings in Files.
export function appRemoval(send: Send) {
  let selected: ReturnType<typeof candidate>;
  let close: (() => void) | undefined;
  let waiting: "reply" | "list" | undefined;
  let read = 0;

  // Observe every selection and inventory change, including disappearance.
  function observe(row: RemovalSelection | undefined) {
    const next = candidate(row);
    const previous = selected;
    if (!next || !previous || next.id !== previous.id || next.source !== previous.source
      || next.publisher !== previous.publisher || next.hasData !== previous.hasData
      || next.installations.length !== previous.installations.length
      || next.installations.some((id, index) => id !== previous.installations[index])) {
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
    const canDeleteData = hasData !== false;

    function cancel() {
      if (close === cancel) {
        close = undefined;
      }
    }

    async function confirm(choice: Choice): Promise<RemovalReply | "closed" | "choose"> {
      if (close !== cancel) {
        return "closed";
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
