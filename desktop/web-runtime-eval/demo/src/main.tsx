import { createRoot } from "react-dom/client";
import "./app.css";
import { App } from "./App";

const tab = new URLSearchParams(location.search).get("tab") ?? "basics";
createRoot(document.getElementById("root")!).render(<App initialTab={tab} />);
