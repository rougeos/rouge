// Entry point. APP_MIN=1 runs the minimal app (a heading and a button), for the benchmark's
// "minimal" row; otherwise the demo app. Dynamic imports keep the minimal app from loading the
// demo's modules.
if (process.env.APP_MIN) await import("./hello.tsx");
else await import("./main.tsx");
