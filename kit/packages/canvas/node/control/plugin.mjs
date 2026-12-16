// Starts the control API (server.mjs) inside a canvas in dev mode, once Vite's server exists,
// when the canvas was launched with KIT_CANVAS_CONTROL (kit-canvas dev and start set it).
export function controlPlugin(workerData) {
  return {
    name: "canvas-control",
    async configureServer(server) {
      if (!process.env.KIT_CANVAS_CONTROL) return;
      const { startControl } = await import("./server.mjs");
      startControl({ vite: server, folders: workerData.canvasFolders ?? [], css: workerData.css });
    },
  };
}
