
test("probe: two pastes that both could not keep something", { timeout: 60000 }, async t => {
  const { calls, until, ops, queue } = await transferHost(t);
  const shown = () => {
    const texts = new Map();
    for (const op of ops) {
      if (op[0] === "c") texts.set(op[1], op[3].text);
      else if (op[0] === "u" && "text" in op[2]) texts.set(op[1], op[2].text);
      else if (op[0] === "d") texts.delete(op[2]);
    }
    return Array.from(texts.values()).filter(Boolean).map(v => v.replace(/[\u2066-\u2069]/gu, ""));
  };
  const put = (name, destination) => queue.enqueue({ name, operation: "copy", source: "", destination }, {
    sourceParent: Uint8Array.of(1), destinationParent: Uint8Array.of(2), item: Uint8Array.of(3),
  });
  put("Holiday", "First");
  put("Draft.txt", "Second");
  await until(() => calls.length === 2);
  for (const call of calls) call.finish({ kind: "copied", completedBytes: 1, isShared: false, notKept: ["attributes"] });
  await delay(500);
  console.log("PROBE two-pastes at once:", JSON.stringify(shown()));
  await delay(4000);
  console.log("PROBE two-pastes after 4.5 s:", JSON.stringify(shown()), "rows", queue.snapshot().transfers.map(r => r.destination + "/" + r.name).join(", "));
  put("Third", "Third place");
  await until(() => calls.length === 3);
  calls[2].finish({ kind: "failed", folder: { copied: 1, total: 2, special: 1, failures: 1, missing: [{ path: "s", reason: "special" }], isNotKept: true } });
  await delay(300);
  console.log("PROBE incomplete row:", shown().filter(v => v.includes("Not copied")).join(" | "));
});
