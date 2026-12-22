// Test doubles for two semantic rows. No native window. Use Kit's existing test host seam
// (packages/react/test/instantly.test.mjs) to observe the actual commits and deliver presses.
import { createElement as h, useState } from "react";
import { render } from "@rouge-kit/react";

function Page({ shouldRefuse }) {
  const [isChecked, setChecked] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const status = shouldRefuse && attempt ? "refused" : isChecked ? "on" : "off";
  return [
    h("view", {
      key: "mail", role: "switch", checked: isChecked,
      onPress() {
        setAttempt(attempt + 1);
        if (!shouldRefuse) {
          setChecked(!isChecked);
        }
      },
    }),
    // Each attempt has a receipt, including a second refusal with the same status.
    h("text", { key: "status", testID: String(attempt) }, status),
  ];
}

export function mount(shouldRefuse, publish) {
  let dispatch;
  let mail;
  const rows = new Map();
  globalThis.__kitHost = {
    connect(listener) { dispatch = listener; },
    request(json) {
      if (JSON.parse(json).op !== "language") {
        throw new Error("Unsupported synchronous request");
      }
      return "null";
    },
    apply(json) {
      const { ops } = JSON.parse(json);
      for (const [op, id, kindOrPatch, props] of ops) {
        if (op === "c") {
          rows.set(id, props);
          if (props.role === "switch") {
            mail = id;
          }
        } else if (op === "u") {
          Object.assign(rows.get(id), kindOrPatch);
        } else if (op !== "a") {
          throw new Error("Unexpected fixture operation");
        }
      }
      const status = [...rows.values()].find(row => row.text !== undefined);
      publish({ isChecked: rows.get(mail).checked, status: status.text });
      return ops.length;
    },
  };
  render(h(Page, { shouldRefuse }));
  return () => dispatch(JSON.stringify({ t: "press", id: mail }));
}
