// The test renderer ships no types; the tests use create(), act() and toJSON().
declare module "react-test-renderer" {
  export function create(el: unknown): any;
  export function act(fn: () => void): void;
}
