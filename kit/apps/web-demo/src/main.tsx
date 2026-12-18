import { render } from "@rouge-kit/react";
import { App } from "./app.tsx";

render(<App start={process.env.WEB_DEMO_URL ?? "https://en.wikipedia.org/wiki/Web_browser"} side={process.env.WEB_DEMO_SIDE ?? "https://example.com/"} />);
