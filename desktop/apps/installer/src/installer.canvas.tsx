// Every page and state of the installer on the canvas, over a fake of its controller. The disks are made up.
import { entry } from "@rouge-kit/canvas";
import { WindowFrame } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { fake, Fakes } from "@rouge-kit/react";
import type { InstallerDisk, InstallerNote, InstallPlan, InstallState } from "@rouge-kit/system/installer";
import { DiskRow } from "./diskRow.tsx";
import { Installer } from "./installer.tsx";
import { InstallerPage as Page } from "./installerPage.tsx";
import { useInstaller, type InstallerPage } from "./useInstaller.ts";

//
// Constants.
//

const OPTIONS = { group: "Desktop/Installer", size: [768, 648], padding: 24, background: "sunken" } as const;

const disk = (id: number, more: Partial<InstallerDisk>): InstallerDisk =>
  ({ id, model: "Empty disk", serial: `S${id}`, sizeBytes: 512_000_000_000, verdict: "erase", holds: [], note: undefined, ...more });

const WINDOWS = disk(12, { model: "Disk with other systems", verdict: "erase_named", holds: ["windows", "linux"], sizeBytes: 1_000_000_000_000 });
const SHARED = disk(15, { verdict: "erase_shared", holds: ["lvm"], note: { code: "set", names: { kind: "LVM" }, sentence: "" } });
const SMALL = disk(13, { model: "Small stick", verdict: "not_offered", sizeBytes: 16_000_000_000, note: { code: "too_small", names: { needed_bytes: "64000000000" }, sentence: "" } });

const running = (more: Partial<InstallState>): InstallState =>
  ({ state: "running", plan: undefined, step: "copying", percent: undefined, note: undefined, isDiskUntouched: false, shouldStartWindows: false, keys: undefined, keysNote: undefined, ...more });

const plan = (one: InstallerDisk, warnings: readonly InstallerNote[] = [], more: Partial<InstallPlan> = {}): InstallPlan =>
  ({ plan: "1", disk: one, windows: [], shouldStartWindows: false, willSetKeys: false, isSecureBootOff: false, warnings, ...more });
const LITTLE_ROOM = { code: "little_room", names: { size_bytes: "64000000000", left_bytes: "21000000000", suggested_bytes: "100000000000" }, sentence: "" };
const KEYS = { code: "keys_delete_platform_only", names: {}, sentence: "" };
const KEYS_GONE = { code: "keys_gone", names: {}, sentence: "" };

//
// Entries.
//

const page = (title: string, shown: InstallerPage) => entry(title, () => (
  <Fakes fakes={[fake(useInstaller, () => ({ page: shown, choosing: undefined, choose: () => {}, back: () => {}, start: () => {}, restart: () => {} }))]}>
    <Installer />
  </Fakes>
), OPTIONS);

export const Looking = page("Looking", { is: "looking" });
export const Lost = page("The service does not answer", { is: "lost" });
export const Refused = page("Refused: no security chip", { is: "refused", note: { code: "no_chip", names: {}, sentence: "" }, shouldStartWindows: false });
export const Welcome = page("First page, then the disks", { is: "disks", disks: [disk(11, {}), WINDOWS, SHARED, SMALL], hasChanged: false, note: undefined, shouldStartWindows: false });
// The page behind the first one, which a picture cannot press its way to.
export const Disks = entry("The disks", () => (
  <WindowFrame title={t`Install Rouge`} width={720} height={600}>
    <Page testID="installer-disks" title={t`Where should Rouge go?`}>
      {[disk(11, {}), WINDOWS, SHARED, SMALL].map(one => <DiskRow key={one.id} disk={one} isBusy={false} onChoose={() => {}} />)}
    </Page>
  </WindowFrame>
), OPTIONS);
export const Blocked = page("A disk that needs more first", { is: "blocked" });
export const Question = page("The last question", { is: "confirm", plan: plan(WINDOWS), isStarting: false });
export const Shared = page("The last question: a disk of a set", { is: "confirm", plan: plan(SHARED), isStarting: false });
export const Warned = page("The last question: a small disk, and the start-up keys", { is: "confirm", plan: plan(disk(11, { sizeBytes: 64_000_000_000 }), [LITTLE_ROOM, KEYS]), isStarting: false });
export const KeysGone = page("The last question: no trusted keys", { is: "confirm", plan: plan(WINDOWS, [KEYS_GONE]), isStarting: false });
export const SetsKeys = page("The last question: it sets the start-up keys", { is: "confirm", plan: plan(WINDOWS, [], { willSetKeys: true }), isStarting: false });
export const SecureBootOff = page("The last question: Secure Boot is off", { is: "confirm", plan: plan(disk(11, {}), [], { isSecureBootOff: true }), isStarting: false });
export const Checking = page("Checking the stick", { is: "running", state: running({ step: "checking", percent: 40 }) });
export const Copying = page("Copying", { is: "running", state: running({}) });
export const Installed = page("Installed", { is: "ended", state: running({ state: "installed", step: undefined, shouldStartWindows: true }) });
export const NotInStartList = page("Installed, not in the start list", { is: "ended", state: running({ state: "installed", step: undefined, note: { code: "start_menu", names: {}, sentence: "" } }) });
export const KeysSet = page("Installed, the start-up keys set", { is: "ended", state: running({ state: "installed", step: undefined, keys: "protected" }) });
export const KeysRefused = page("Installed, Windows would not start with the keys", { is: "ended", state: running({ state: "installed", step: undefined, keys: "failed", keysNote: { code: "windows_would_not_start", names: {}, sentence: "" }, shouldStartWindows: true }) });
export const KeysNotSet = page("Installed, the start-up keys not set", { is: "ended", state: running({ state: "installed", step: undefined, keys: "failed" }) });
export const Failed = page("Failed after the disk was erased", { is: "ended", state: running({ state: "failed", step: undefined, note: { code: "copying", names: {}, sentence: "" } }) });
