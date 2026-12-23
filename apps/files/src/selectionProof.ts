import type { WindowState } from "./windowState.ts";

// The source observes the listed parent and the exact entries in request
// order, without opening them. A missing identity never matches another.
interface Observation {
  readonly parent: Uint8Array;
  readonly items: readonly (Uint8Array | undefined)[];
}

export type ObserveSelection = (state: WindowState, signal: AbortSignal) => Promise<Observation | undefined>;

function token(bytes?: Uint8Array) {
  return bytes?.length ? Buffer.from(bytes.buffer, bytes.byteOffset, bytes.length).toString("base64") : undefined;
}

export function selectionProof(state: WindowState, observation: Observation): string | undefined {
  const parent = token(observation.parent);
  if (!parent || observation.items.length !== state.selected.length) return;
  const items = observation.items.map(token);
  if (!items.some(Boolean)) return;
  return JSON.stringify({ version: 1, path: state.path, names: state.selected, parent, items });
}

export async function confirmedSelection(
  state: WindowState, proof: string | null, observe: ObserveSelection, signal: AbortSignal,
): Promise<readonly string[]> {
  if (!proof) return [];
  try {
    const record = JSON.parse(proof);
    if (record?.version !== 1 || record.path !== state.path || !record.parent
      || !Array.isArray(record.names) || record.names.length !== state.selected.length
      || !Array.isArray(record.items) || record.items.length !== state.selected.length
      || !state.selected.every((name, index) => record.names[index] === name)) {
      return [];
    }
    const current = await observe(state, signal);
    if (signal.aborted || !current || current.items.length !== state.selected.length
      || token(current.parent) !== record.parent) return [];
    return state.selected.filter((_, index) =>
      record.items[index] && token(current.items[index]) === record.items[index]);
  } catch {
    // Unreadable evidence or an unavailable source cannot prove a selection.
    return [];
  }
}
