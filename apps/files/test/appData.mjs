import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import manifest from "../package.json" with { type: "json" };

// Simulate the launcher in each test process, always under a generated Home.
export async function provisionData(home, id = manifest.kit.id) {
  const base = id === manifest.kit.id + ".Devel" ? join(home, ".local", "share") : join(home, "apps");
  const data = join(base, id, "data");
  await mkdir(data, { recursive: true, mode: 0o700 });
  process.env.HOME = home;
  process.env.KIT_APP_ID = id;
  process.env.XDG_DATA_HOME = data;
  delete process.env.XDG_CACHE_HOME;
  return data;
}
