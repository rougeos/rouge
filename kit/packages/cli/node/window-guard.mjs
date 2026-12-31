// On a Mac, no window opens for an agent (T2924). The Mac is the person's own desk: a window that
// an agent opens takes the keyboard from them while they work. An agent takes pictures with no
// window (kit/apps/canvas/dev/snapshot-mac), and runs what needs a window on a hosted runner or
// the test machine.

/** What the harnesses set in the shell of an agent's commands: Claude Code, Codex, agy
 *  (Antigravity), Gemini CLI; `AI_AGENT` by more than one of them. */
export const AGENT_VARIABLES = [
  "CLAUDECODE",
  "AI_AGENT",
  "CODEX_THREAD_ID",
  "CODEX_SANDBOX",
  "CODEX_CI",
  "ANTIGRAVITY_AGENT",
  "ANTIGRAVITY_CONVERSATION_ID",
  "GEMINI_CLI",
];

/** The two ways past. The first is the person's own press (the Tasks app's Open Preview), which may
 *  run in an app that was started from an agent's shell. The second is for a Mac that is nobody's
 *  desk: the test machine or a hosted runner. An agent sets neither on the person's Mac. */
export const WINDOW_MARKS = ["KIT_WINDOW_FOR_OWNER", "KIT_WINDOW_ON_TEST_MACHINE"];

/** Whether this start draws off screen: the renderer's headless host, which `kit-canvas snapshot`
 *  asks for with `--realtime` beside the inspect socket. Without both, `--scale` and the other
 *  flags of the renderer open a window like any start. */
export function isOffscreenStart(env, backendArgs) {
  return !!env.KIT_INSPECT && backendArgs.includes("--realtime") && !backendArgs.includes("--native");
}

/** Why this start must open no window, in one line; undefined where it may. */
export function windowRefusal({ platform, env, backendArgs }) {
  if (platform !== "darwin") return undefined;
  const agent = AGENT_VARIABLES.find((name) => env[name]);
  if (!agent || WINDOW_MARKS.some((name) => env[name] === "1") || isOffscreenStart(env, backendArgs)) return undefined;
  return `kit: no window opens for an agent on a Mac (${agent} is set; T2924). For pictures use kit/apps/canvas/dev/snapshot-mac; for a running app, a hosted runner (kit/tests/tools/remote start --hosted --macos).`;
}

/** Ends this process before it opens a window it must not. The marks are taken out of the
 *  environment, so that no program the app starts is handed them. */
export function refuseAgentWindow(backendArgs) {
  const why = windowRefusal({ platform: process.platform, env: process.env, backendArgs });
  if (why) {
    process.stderr.write(why + "\n");
    process.exit(1);
  }
  for (const name of WINDOW_MARKS) delete process.env[name];
}
