// The images, the colors and the apps that can be linked (src/environments.ts; T2940, T2952), over the
// package's stand-in, the service of an image before 37 included. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { current, watch } from "../src/family.ts";
import { ENVIRONMENT_COLORS, environmentsAt } from "../src/environments.ts";
import { fakeDevelopmentEnvironments, fakeEnvironmentImages, fakeEnvironmentLinks, startFakeEnvironments } from "../src/testing.ts";

const ID = "0123456789ab";
const ONE = { id: ID, name: "Development", folders: ["/home/ada/files/Projects"] };
const IMAGES = [
  { id: "a", name: "A 1", image: "registry.example/a:1", isDefault: false },
  { id: "b", name: "B 2", image: "registry.example/b:2", isDefault: true },
];
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function until(isSo, what) {
  const giveUp = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < giveUp, `not seen: ${what}`);
    await pause(10);
  }
}

async function started(t, start = { environments: [ONE], images: IMAGES }) {
  const state = { end: undefined, parameters: [] };
  const fake = await startFakeEnvironments(start, (call, serve) => {
    state.parameters.push([call.method, call.parameters]);
    return state.end ? state.end(call, serve) : serve();
  });
  t.after(() => fake.stop());
  return { fake, state, service: fake.developmentEnvironmentsService, links: fake.linksService };
}

async function all(service) {
  const read = await service.read();
  assert.equal(read.kind, "read");
  return read.environments;
}

const nowhere = () => environmentsAt({ file: "/nonexistent/requests", socket: { path: "/nonexistent/sessions.sock" } });

test("the eight colors, as the service names them", () => {
  assert.deepEqual(ENVIRONMENT_COLORS, ["red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"]);
});

test("the list says each environment's image and color, and so do the links and the requests", async (t) => {
  const { fake, service, links } = await started(t, {
    environments: [{ ...ONE, color: "teal", image: "registry.example/a:1" }, { id: "ba9876543210", name: "server" }],
    images: IMAGES, links: { "org.example.Editor": [ID] },
  });
  const [first, second] = await all(service);
  assert.deepEqual([first.color, first.image], ["teal", "registry.example/a:1"]);
  // Left out: a color that no other has, and the default's image, as the service gives them.
  assert.deepEqual([second.color, second.image], ["red", "registry.example/b:2"]);
  const read = await links.read();
  assert.deepEqual(read.apps[0].environments, [{ id: ID, name: "Development", color: "teal" }]);
  let said;
  t.after(fake.environments.watchRequests((requests) => { said = requests; }));
  await until(() => said?.environments.length === 2, "the requests");
  assert.deepEqual(said.environments, [{ id: ID, name: "Development", color: "teal" }, { id: "ba9876543210", name: "server", color: "red" }]);
});

test("a color that is missing, not one of the eight or not a word is left out, never guessed", async (t) => {
  const { state, service } = await started(t);
  for (const color of [undefined, null, "mauve", "Red", "constructor", 3]) {
    state.end = (call) => call.answer({ environments: [{ ...ONE, color, state: "stopped", sessions: [], ended: [] }] });
    const [one] = await all(service);
    assert.equal("color" in one, false, String(color));
    assert.equal("image" in one, false);
  }
});

test("the images in the order to show, the default marked", async (t) => {
  const { service } = await started(t);
  assert.deepEqual(await service.images(), { kind: "read", images: IMAGES, past: [] });
});

const PAST = [{ name: "Debian 13", image: "registry.example/past:13" }];

test("the images that were offered once come beside the offered ones, and none of them makes anything", async (t) => {
  const { service } = await started(t, { environments: [], images: IMAGES, pastImages: PAST });
  assert.deepEqual(await service.images(), { kind: "read", images: IMAGES, past: PAST });
});

test("a list of past images that is missing or not understood leaves the offered ones", async (t) => {
  const { state, service } = await started(t);
  const images = IMAGES.map(({ isDefault, ...one }) => ({ ...one, default: isDefault }));
  for (const past of [undefined, null, 3, "Debian 13", {}, [null], [{ name: "Debian 13" }], [{ name: 13, image: "registry.example/past:13" }]]) {
    state.end = (call) => call.answer({ images, past });
    assert.deepEqual(await service.images(), { kind: "read", images: IMAGES, past: [] }, JSON.stringify(past));
  }
});

test("an environment is made with the chosen image, or with the default where none is given", async (t) => {
  const { state, service } = await started(t, { environments: [], images: IMAGES });
  await service.create("Web", ["/a"], { image: "a" });
  await service.create("Site", ["/a"]);
  assert.deepEqual((await all(service)).map(({ name, image }) => [name, image]), [["Web", "registry.example/a:1"], ["Site", "registry.example/b:2"]]);
  const sent = state.parameters.filter(([method]) => method === "Create").map(([, parameters]) => parameters);
  assert.deepEqual(sent, [{ name: "Web", folders: ["/a"], image: "a" }, { name: "Site", folders: ["/a"] }]);
  assert.deepEqual(await service.create("Web", ["/a"], { image: "gone" }), { kind: "refused", reason: "image" });
  assert.equal((await all(service)).length, 2);
});

test("new environments get colors that no other has, while one is left", async (t) => {
  const { service } = await started(t, { environments: [{ ...ONE, color: "orange" }] });
  for (let i = 0; i < 7; i++) await service.create(`e${i}`, ["/a"]);
  assert.deepEqual((await all(service)).map(({ color }) => color).sort(), [...ENVIRONMENT_COLORS].sort());
  assert.equal((await service.create("ninth", ["/a"])).kind, "done");
});

test("a color is changed, the followed list shows it when the call ends, and another word is refused", async (t) => {
  const { fake, service } = await started(t, { environments: [{ ...ONE, color: "blue", state: "running" }] });
  const list = fake.developmentEnvironments.list;
  t.after(watch(list, () => {}));
  await until(() => current(list).kind === "value", "a value");
  assert.deepEqual(await service.setColor(ID, "pink"), { kind: "done" });
  const one = current(list).value.environments[0];
  assert.deepEqual([one.color, one.state], ["pink", "running"]);
  assert.deepEqual(await service.setColor(ID, "mauve"), { kind: "refused", reason: "color" });
  assert.deepEqual(await service.setColor("gone", "red"), { kind: "refused", reason: "noEnvironment" });
});

test("a color's change refused, and a lost reply, which is not known and not sent again", async (t) => {
  const { fake, state, service } = await started(t);
  for (const [said, reason] of [["not_in_dev_mode", "notInDevMode"], ["not_allowed", "notAllowed"], ["failed", "failed"]]) {
    state.end = (call) => call.fail("Refused", { reason: said });
    assert.deepEqual(await service.setColor(ID, "red"), { kind: "refused", reason });
  }
  for (const [method, change] of [["SetColor", () => service.setColor(ID, "red")], ["Create", () => service.create("Web", ["/a"], { image: "a" })]]) {
    // Done, and the reply lost: the list says so.
    state.end = (call, serve) => {
      if (call.method !== method) return serve();
      call.close();
    };
    const before = fake.calls.length;
    assert.deepEqual(await change(), { kind: "notKnown" });
    await pause(300);
    assert.deepEqual(fake.calls.slice(before).filter((one) => one === method), [method]);
  }
  assert.deepEqual(await nowhere().developmentEnvironmentsService.setColor(ID, "red"), { kind: "refused", reason: "noService" });
});

test("the apps that can be linked, and none is an answer of its own", async (t) => {
  const { fake, links } = await started(t, { linkableApps: ["org.example.Ide", "org.example.Editor"] });
  assert.deepEqual(await links.linkableApps(), { kind: "read", apps: ["org.example.Editor", "org.example.Ide"] });
  fake.set({ linkableApps: [] });
  assert.deepEqual(await links.linkableApps(), { kind: "read", apps: [] });
});

test("the list's changes ask for neither the images nor the apps", async (t) => {
  const { fake, service } = await started(t);
  const lists = [fake.developmentEnvironments.list, fake.links.list];
  for (const list of lists) t.after(watch(list, () => {}));
  await until(() => lists.every((list) => current(list).kind === "value"), "values");
  await service.rename(ID, "Web");
  await service.setColor(ID, "red");
  await pause(200);
  assert.deepEqual(fake.calls.filter((method) => method === "Images" || method === "Apps"), []);
});

test("slow apps are waited for longer than other calls", async (t) => {
  const { state, links } = await started(t, { linkableApps: ["org.example.Ide"] });
  state.end = (call, serve) => (call.method === "Apps" ? void setTimeout(serve, 10_500) : serve());
  assert.deepEqual(await links.linkableApps(), { kind: "read", apps: ["org.example.Ide"] });
});

test("an older service is told apart from an empty answer, and changes nothing", async (t) => {
  const { fake, state, service, links } = await started(t, { environments: [ONE], isOlder: true });
  assert.deepEqual(await service.images(), { kind: "unsupported" });
  assert.deepEqual(await links.linkableApps(), { kind: "unsupported" });
  assert.deepEqual(await service.setColor(ID, "red"), { kind: "refused", reason: "unsupported" });
  const [one] = await all(service);
  assert.equal("color" in one, false);
  // It named the image already, and passes over one that is asked for.
  assert.equal(typeof one.image, "string");
  assert.equal((await service.create("Web", ["/a"], { image: "a" })).kind, "done");
  assert.equal(state.parameters.filter(([method]) => method === "Create").length, 1);
  assert.equal(fake.calls.includes("SetColor"), true);
});

test("images and apps: a refusal, no service and an answer that is not understood are each their own", async (t) => {
  const { state, service, links } = await started(t);
  for (const read of [(of) => of.developmentEnvironmentsService.images(), (of) => of.linksService.linkableApps()]) {
    const mine = { developmentEnvironmentsService: service, linksService: links };
    state.end = (call) => call.fail("Refused", { reason: "failed" });
    assert.deepEqual(await read(mine), { kind: "refused", reason: "failed" });
    state.end = (call) => call.fail("Refused", { reason: "not_allowed" });
    assert.deepEqual(await read(mine), { kind: "refused", reason: "notAllowed" });
    state.end = (call) => call.answer({});
    assert.deepEqual(await read(mine), { kind: "notRead", reason: "unreadable" });
    state.end = (call) => call.close();
    assert.deepEqual(await read(mine), { kind: "notRead", reason: "closed" });
    assert.deepEqual(await read(nowhere()), { kind: "noService" });
  }
});

test("the fakes of a canvas entry", () => {
  assert.equal(fakeEnvironmentImages.kind, "read");
  assert.equal(fakeEnvironmentImages.images.filter(({ isDefault }) => isDefault).length, 1);
  assert.equal(fakeEnvironmentLinks.linkableApps.kind, "read");
  for (const { color, image } of fakeDevelopmentEnvironments.ready.environments) assert.ok(ENVIRONMENT_COLORS.includes(color) && image);
});
