import type { InstalledApp } from "@rouge-kit/system";

// The selected Files entry with facts from Kit's installed apps list. Until
// the platform supplies installation evidence, neither choice is available.
export interface RemovalSelection extends Pick<InstalledApp, "id" | "source" | "place" | "isInImage"> {
  readonly isInstalled: boolean;
  readonly isSystemApp: boolean;
  readonly publisher?: string;
  readonly hasData?: boolean;
  readonly installation?:
    | { readonly kind: "value"; readonly value: string }
    | { readonly kind: "missing"; readonly reason: "not-recorded" | "not-known" };
}

interface RemovalTarget {
  readonly id: string;
  readonly source: string;
  readonly place: "account";
  // Absent only for a confirmed unrecorded installation (keep only).
  readonly installation: string | undefined;
}

type Choice = "keep" | "delete";
type Reply = "accepted" | "changed" | "refused" | "unknown";

// A recipient must compare this target with the current installation at
// delivery. A reinstall can happen entirely between two readings in Files.
export function appRemoval(send: (target: RemovalTarget, choice: Choice) => Promise<Reply>) {
  let selected: ReturnType<typeof candidate>;
  let close: (() => void) | undefined;
  let waiting: "reply" | "list" | undefined;
  let read = 0;

  // Observe every selection and inventory change, including disappearance.
  function observe(row: RemovalSelection | undefined) {
    const next = candidate(row);
    if (!next || !selected || next.id !== selected.id || next.source !== selected.source
      || next.publisher !== selected.publisher || next.hasData !== selected.hasData
      || next.installation !== selected.installation) {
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
    const { id, source, place, installation, hasData } = selected;
    const target = { id, source, place, installation };
    const canDeleteData = installation !== undefined && hasData !== false;

    function cancel() {
      if (close === cancel) {
        close = undefined;
      }
    }

    async function confirm(choice: Choice): Promise<Reply | "closed" | "choose"> {
      if (close !== cancel) {
        return "closed";
      }
      if (choice === "delete" && installation === undefined) {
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
    return { canDeleteData, get isOpen() { return close === cancel; }, cancel, confirm };
  }

  return { observe, beginList, ask };
}

// Capture scalar values only. Size, display date and build are not identity.
function candidate(row: RemovalSelection | undefined) {
  if (!row || !row.id || !row.source || row.place !== "account" || row.isInImage !== false
    || row.isSystemApp !== false || row.isInstalled !== true) {
    return;
  }
  const { id, source, place, publisher, hasData, installation } = row;
  let record: string | undefined;
  if (installation?.kind === "value") {
    if (typeof installation.value !== "string" || !installation.value || "reason" in installation) {
      return;
    }
    record = installation.value;
  } else if (installation?.kind !== "missing" || installation.reason !== "not-recorded" || "value" in installation) {
    return;
  }
  return { id, source, place, publisher, hasData, installation: record } as const;
}
