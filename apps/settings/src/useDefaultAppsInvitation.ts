import { useEffect, useEffectEvent, useMemo, useState } from "react";
import { readSettingsLink } from "@rouge-kit/apps";
import { controller, onLaunch } from "@rouge-kit/react";
import type { DefaultApp, prepareDefaultAppsSearch } from "./defaultAppsSearch.ts";

//
// Types.
//

type KindAppsResult =
  | (DefaultApp & { readonly kind: "apps" })
  | { readonly kind: "unknownKind" }
  | { readonly kind: "unavailable"; readonly reason: "sandboxed" | "timedOut" };

type Answer = KindAppsResult | { readonly kind: "failed" };

type Selection =
  | { readonly kind: "page" }
  | { readonly kind: "manual"; readonly fileKind: string }
  | { readonly kind: "invited"; readonly fileKind: string; readonly detail?: { readonly snapshot: symbol; readonly answer: Answer } };

//
// Controller.
//

// Prepare search once per list or language change. An invited type without
// a handler may have a detail even though it has no row in the list.
export const useDefaultAppsInvitation = controller(function useDefaultAppsInvitation(
  appsForKind: (kind: string) => Promise<KindAppsResult>,
  search: ReturnType<typeof prepareDefaultAppsSearch>,
  query: string,
) {
  const findChoice = useEffectEvent(appsForKind);
  const [selection, setSelection] = useState<Selection>();
  // Keep only a token with the answer, never an earlier list.
  const snapshot = useMemo(() => Symbol(), [search]);
  const { rows, selected } = search(query, selection && selection.kind !== "page" ? selection.fileKind : undefined);
  const invitation = selection?.kind === "invited" ? selection : undefined;
  const answer = invitation?.detail?.snapshot === snapshot ? invitation.detail.answer : undefined;
  const request = !selected && !answer ? invitation : undefined;

  useEffect(() => onLaunch(launch => {
    if (launch.kind !== "link") return;
    const page = readSettingsLink(launch.uri);
    if (page?.page !== "apps.defaults") return;
    setSelection(page.kind ? { kind: "invited", fileKind: page.kind } : { kind: "page" });
  }), []);

  useEffect(() => {
    if (!request) return;
    let active = true;
    const read = async () => {
      let result: Answer;
      try {
        result = await findChoice(request.fileKind);
      } catch {
        result = { kind: "failed" };
      }
      if (!active) return;
      // Follow Kit's canonical kind after an alias. Only Kit's row or
      // answer reaches the page, never the text from the link.
      const fileKind = result.kind === "apps" ? result.fileKind : request.fileKind;
      setSelection(current => current === request
        ? { kind: "invited", fileKind, detail: { snapshot, answer: result } }
        : current);
    };
    void read();
    return () => { active = false; };
  }, [request, snapshot]);

  const detail = selected ? { ...selected, kind: "apps" as const }
    : request ? { kind: "loading" as const }
    : selection?.kind === "page" ? selection : answer;

  return {
    rows,
    detail,
    // Leaving the page clears the selection and retires any lookup.
    select: (fileKind: string | undefined) => setSelection(fileKind === undefined ? undefined : { kind: "manual", fileKind }),
  };
});
