import { useEffect, useMemo, useRef, useState } from "react";
import { appsForKind, openableKinds, readSettingsLink, type KindResult, type KindsResult } from "@rouge-kit/apps";
import { languageTag, t, useLocale } from "@rouge-kit/intl";
import { controller, onLaunch } from "@rouge-kit/react";
import { prepareDefaultAppsSearch } from "./defaultAppsSearch.ts";

//
// Types.
//

type List = KindsResult | { readonly kind: "loading" } | { readonly kind: "failed" };
type Answer = KindResult | { readonly kind: "failed" };

export interface DefaultAppsController {
  readonly list: List;
  readonly detail: Answer | { readonly kind: "page" } | { readonly kind: "loading" } | undefined;
  readonly refresh: () => void;
  /** Leaving the page clears the selection and retires any lookup. */
  readonly select: (fileKind: string | undefined) => void;
}

type Selection =
  | { readonly kind: "page" }
  | { readonly kind: "manual"; readonly fileKind: string }
  | { readonly kind: "invited"; readonly fileKind: string; readonly detail?: { readonly snapshot: symbol; readonly answer: Answer } };

//
// Controller.
//

export const useDefaultApps = controller(function useDefaultApps(query: string): DefaultAppsController {
  const { language } = useLocale();
  const [list, setList] = useState<List>({ kind: "loading" });
  const pending = useRef<Promise<KindsResult> | undefined>(undefined);
  const [selection, setSelection] = useState<Selection>();

  // Share an in-flight read across repeated effects and refresh presses.
  useEffect(() => {
    if (list.kind !== "loading") return;
    let active = true;
    const settle = (result: List) => {
      if (!active) return;
      pending.current = undefined;
      setList(result);
    };
    pending.current ??= openableKinds();
    void pending.current.then(settle, () => settle({ kind: "failed" }));
    return () => { active = false; };
  }, [list]);

  // A failed list says nothing about which types have handlers. Keep the
  // invitation while waiting for a fresh list, without showing old choices.
  const search = useMemo(() => list.kind === "kinds"
    ? prepareDefaultAppsSearch(list.kinds, languageTag(language), group => group === "web" ? t.string`Browser` : t.string`Mail`)
    : undefined, [list, language]);
  const snapshot = useMemo(() => Symbol(), [list]);
  const { rows, selected } = search?.(query, selection && selection.kind !== "page" ? selection.fileKind : undefined) ?? {};
  const invitation = selection?.kind === "invited" ? selection : undefined;
  const answer = invitation?.detail?.snapshot === snapshot ? invitation.detail.answer : undefined;
  const request = search && !selected && !answer ? invitation : undefined;

  useEffect(() => onLaunch(launch => {
    if (launch.kind !== "link") return;
    const page = readSettingsLink(launch.uri);
    if (page?.page !== "apps.defaults") return;
    setSelection(page.kind ? { kind: "invited", fileKind: page.kind } : { kind: "page" });
  }), []);

  // An invited type with no installed viewer may have no row in the list.
  useEffect(() => {
    if (!request) return;
    let active = true;
    const read = async () => {
      let result: Answer;
      try {
        result = await appsForKind(request.fileKind);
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
    list: list.kind === "kinds" ? { kind: "kinds", kinds: rows ?? [] } : list,
    detail: search ? detail : undefined,
    refresh: () => setList(current => current.kind === "loading" ? current : { kind: "loading" }),
    select: (fileKind: string | undefined) => setSelection(fileKind === undefined ? undefined : { kind: "manual", fileKind }),
  };
});
