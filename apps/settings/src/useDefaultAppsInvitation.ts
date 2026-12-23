import { useEffect, useEffectEvent, useState } from "react";
import { readSettingsLink, type AppsResult, type SettingsPage } from "@rouge-kit/apps";
import { controller, onLaunch } from "@rouge-kit/react";

//
// Types.
//

// The same choice Files gets for a file. Settings needs a reader by kind,
// including link handlers. A well-formed kind may have no row here.
type KindAppsResult =
  | Extract<AppsResult, { kind: "apps" }>
  | { readonly kind: "unknownKind" }
  | { readonly kind: "unavailable"; readonly reason: "sandboxed" | "timedOut" };

export type DefaultAppsInvitation =
  | { readonly kind: "page" }
  | { readonly kind: "loading" }
  | { readonly kind: "failed" }
  | KindAppsResult;

//
// Controller.
//

// Keep the caller's text out of the result. Only the local row can name a
// choice, including when the saved app is gone or preferences are unreadable.
export const useDefaultAppsInvitation = controller(function useDefaultAppsInvitation(
  appsForKind: (kind: string) => Promise<KindAppsResult>,
): DefaultAppsInvitation | undefined {
  const findChoice = useEffectEvent(appsForKind);
  const [invitation, setInvitation] = useState<SettingsPage | DefaultAppsInvitation>();

  useEffect(() => onLaunch(launch => {
    if (launch.kind !== "link") return;
    const page = readSettingsLink(launch.uri);
    if (page?.page === "apps.defaults") setInvitation(page);
  }), []);

  useEffect(() => {
    if (!invitation || !("page" in invitation) || !invitation.kind) return;
    const kind = invitation.kind;
    const read = async () => {
      let result: DefaultAppsInvitation;
      try {
        result = await findChoice(kind);
      } catch {
        result = { kind: "failed" };
      }
      // Two identical links are two invitations. Never replace a newer one.
      setInvitation(current => current === invitation ? result : current);
    };
    void read();
  }, [invitation]);

  if (!invitation || !("page" in invitation)) return invitation;
  return invitation.kind ? { kind: "loading" } : { kind: "page" };
});
