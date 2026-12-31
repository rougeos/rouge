// A made list of cities of the real one's size and make-up, for the trials (T2962).
import { FAKE_CITY_HEADER } from "../src/citiesTesting.ts";

/** 64,820 lines of about 82 bytes, the columns filled about as often as the real ones. */
export function madeList() {
  let seed = 1;
  const random = (most) => (seed = (seed * 48271) % 2147483647) % most;
  const syllables = "ka,lo,mi,ren,ta,vu,sel,dor,an,berg,ville,ón,é,ü,ham,ton,sk,ia".split(",");
  const word = () => {
    const made = Array.from({ length: 2 + random(3) }, () => syllables[random(syllables.length)]).join("");
    return made[0].toUpperCase() + made.slice(1);
  };
  const lines = Array.from({ length: 64820 }, (_, i) => {
    const name = random(4) === 0 ? `${word()} ${word()}` : word();
    const often = (percent, made) => (random(100) < percent ? made : "");
    const country = String.fromCharCode(65 + random(10), 65 + random(26));
    return [
      i + 1, name, often(5, name + "en"), often(4, name + "e"), often(4, name + "a"), often(4, name + "o"), often(3, name + "i"),
      often(30, "城市镇区".slice(random(3)) + "山河".slice(random(2))), often(11, "서울부산".slice(random(3)) + "시"), often(15, "Город " + name.toLowerCase()),
      country, `Region ${random(3600)}`, "12.34", "-56.78", "America/Argentina/Buenos_Aires", 1000,
    ].join("\t");
  });
  return [FAKE_CITY_HEADER, ...lines].join("\n") + "\n";
}
