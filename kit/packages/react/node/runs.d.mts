export interface RunRecord {
  readonly run: string;
  readonly windows: readonly string[];
}
export const MOST_WINDOWS: number;
export const MOST_ID_BYTES: number;
export function runsFolder(env: Readonly<Record<string, string | undefined>>, id: string | undefined): string | undefined;
export function unitName(id: string): string;
export function readRecord(file: string): RunRecord | undefined;
export function writeRecord(folder: string, name: string, run: string, windows: readonly string[]): boolean;
export function recordCrash(env: Readonly<Record<string, string | undefined>>, id: string | undefined): void;
