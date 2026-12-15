// packages/live-query imports React's hooks for useLiveQuery; the Solid port uses only its LiveDb
// class (see live.ts), so `react` resolves here in the Solid bundle.
const no = () => { throw new Error("React hooks are not available in the Solid build; use live.ts"); };
export const useCallback = no;
export const useSyncExternalStore = no;
