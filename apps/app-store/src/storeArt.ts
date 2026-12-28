import { trees, bird, notebookText, languages, earth, libraryBig, school, graduationCap, flaskConical, audioLines, mic, drum, piano, cassetteTape, guitar, audioWaveform, listMusic, slidersVertical, brush, camera, headphones, listTodo, bookOpen, gamepad2, codeXml, wrench, penTool, film, music, notebook, leaf, puzzle, terminal, compass, palette, aperture, radio, calendar, telescope, dice5, code, clock, folder } from "@rouge-kit/icons";
// Local, original artwork for the generated catalog. No remote images or fonts.
const encoder = new TextEncoder();
const art = (w: number, h: number, body: string) => ({ bytes: encoder.encode(
  `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${body}</svg>`,
) });

const stars = Array.from({ length: 175 }, (_, i) => {
  const x = (i * 473 + (i * i * 3)) % 1000;
  const y = (i * 71 + i * i * 89) % 285;
  const r = 0.55 + (i % 5) * 0.22;
  return `<circle cx="${x}" cy="${y}" r="${r}" opacity="${0.23 + i % 7 / 11}"/>`;
}).join("");

export const ORBIT = art(1000, 300, `
<defs>
 <linearGradient id="sky" x1="0%" x2="96%" y2="24%">
  <stop stop-color="#121437"/><stop offset=".38" stop-color="#202466"/><stop offset=".76" stop-color="#6645a7"/><stop offset="1" stop-color="#df7a9a"/>
 </linearGradient>
 <radialGradient id="sun"><stop stop-color="#fff4cc"/><stop offset=".36" stop-color="#ffb08e"/><stop offset="1" stop-color="#ff9c9a" stop-opacity="0"/></radialGradient>
 <radialGradient id="gas" cx="78%" cy="15%" r="90%">
  <stop stop-color="#fff8d9"/><stop offset=".24" stop-color="#ffcb90"/><stop offset=".49" stop-color="#fa8076"/><stop offset=".7" stop-color="#ca527a"/><stop offset=".88" stop-color="#723273"/><stop offset="1" stop-color="#37205d"/>
 </radialGradient>
 <linearGradient id="rim"><stop stop-color="#ffa3a0"/><stop offset=".4" stop-color="#ffdcac"/><stop offset=".73" stop-color="#ffecd5"/><stop offset="1" stop-color="#fffcef"/></linearGradient>
 <linearGradient id="shade"><stop stop-color="#101537" stop-opacity=".83"/><stop offset=".6" stop-color="#201655" stop-opacity="0"/></linearGradient>
 <clipPath id="globe"><circle r="107"/></clipPath>
</defs>
<rect width="1000" height="300" fill="url(#sky)"/>
<ellipse cx="800" cy="329" rx="460" ry="277" fill="url(#sun)"/>
<g fill="#fffcfb">${stars}</g>
<g stroke="#fffce8" stroke-linecap="round">
 <path d="M456 152l91-42m285-62 48-21" opacity=".62"/><path d="M453 153l15-7m362-97 9-4" stroke-width="2"/>
 <path d="M521 44v16m-8-8h16m378 128v16m-8-8h16"/>
</g>
<g transform="translate(695 145) rotate(-19)">
 <ellipse rx="235" ry="37" fill="none" stroke="#eabfef" stroke-width="11" opacity=".7"/>
 <ellipse rx="261" ry="47" fill="none" stroke="#fce8cc" opacity=".7"/>
 <circle r="107" fill="url(#gas)"/>
 <g clip-path="url(#globe)" fill="none">
  ${Array.from({length:23},(_,i)=>`<path d="M-130 ${i*10-104}q130 38 260 -6" stroke="${i%4?"#ffd4a8":"#ac4774"}" stroke-width="${i%5*2+1}" opacity="${i%4===0?".21":".13"}"/>`).join("")}
  <path d="M-98-70Q-44 66 113 77L85 119H-115Z" fill="#401857" opacity=".23"/>
 </g>
 <g fill="none" stroke="url(#rim)">
  <path d="M-235 0a235 37 0 0 0 470 0" stroke-width="12"/>
  <path d="M-254 0a254 45 0 0 0 508 0" stroke-width="2"/>
  <path d="M-206 0a206 27 0 0 0 412 0" stroke-width="3"/>
 </g>
</g>
<circle cx="859" cy="179" r="18" fill="url(#gas)"/>
<circle cx="467" cy="91" r="9" fill="url(#gas)"/>
<path d="M0 265L300 238L434 261L529 243L581 256L688 240L736 255L830 226L883 238L973 193L1000 205V300H0Z" fill="#7f4487"/>
<path d="M0 268L301 250L494 277L591 266L683 288L748 267L818 259L891 225L917 231L1000 193V300H0Z" fill="#462d6a"/>
<path d="M0 228L312 234L400 223L547 270L745 299L902 257L1000 243V300H0Z" fill="#18183f"/>
<rect width="1000" height="300" fill="url(#shade)"/>`);

const stamps = [
  ["#242055","#603ab9",'<circle cx="52" cy="50" r="26" fill="#ff897c"/><path d="M53 25A26 26 0 0 1 75 61L38 29Z" fill="#ffd0a1"/><ellipse cx="52" cy="51" rx="44" ry="10" transform="rotate(-22 52 51)" stroke-width="4" stroke="#fff2c8" fill="none"/>'],
  ["#ffcb61","#f34346",'<path d="M23 76L26 56L67 15Q70 12 75 17L84 26Q87 29 82 34L43 73Z" fill="white"/><path d="M23 76L26 56L43 73Z" fill="#603463"/><path d="M29 52L49 68M37 44L57 60" stroke="#fec87c" stroke-width="3"/><path d="M18 83Q41 96 80 72" stroke="#7b2852" stroke-width="5" fill="none" stroke-linecap="round"/>'],
  ["#2b2441","#0c0b21",'<g fill="#eabaef">'+[22,38,61,43,72,50,26].map((n,i)=>`<rect x="${16+10*i}" y="${50-n/2}" width="7" height="${n}" rx="3.5" fill="${["#ff8661","#ff5989","#ed47c4","#bd6ff7","#9b83ff","#7aafff","#69dfff"][i]}"/>`).join("")+'</g>'],
  ["#68e6d4","#0983b1",'<path d="M20 26Q20 20 26 20H75Q81 20 81 26V76Q81 82 75 82H26Q20 82 20 76Z" fill="#fff"/><path d="M34 51L46 63L69 38" stroke="#0d967b" stroke-width="10" stroke-linecap="round" stroke-linejoin="round" fill="none"/>'],
  ["#8ac0ff","#6057e9",'<g transform="translate(50 50)">'+Array.from({length:6},(_,i)=>`<path d="M-13 -35Q-2-39 14-35L30-14H-2Z" transform="rotate(${i*60})" fill="${["#ffdc67","#ff9c44","#ff5a70","#f2a8ff","#b1faff","#55e3cb"][i]}"/>`).join("")+'<circle r="13" fill="#242763"/></g>'],
  ["#7195ff","#1950b9",'<path fill="#def7ff" d="M14 68L75 13L64 52L86 65L37 83Z"/><path fill="#70dbfb" d="M14 68L64 52L37 83Z"/><path fill="white" d="M14 68L48 26L75 13Z"/>'],
  ["#dd90ff","#8a34c9",'<path fill="white" d="M22 18L78 49L22 81Z"/><circle cx="69" cy="70" r="15" fill="#ffb557"/>'],
  ["#58c578","#14695d",'<circle cx="70" cy="30" r="11" fill="#ffe597"/><path fill="#dafff5" d="M8 81L36 25L55 61L70 43L92 81Z"/><path fill="#7ae3b8" d="M30 81L70 43L92 81Z"/>'],
  ["#354567","#0a1027",'<path stroke="#acffe1" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" fill="none" d="M21 31L42 49L21 67M51 68H75"/>'],
  ["#ffea93","#fb9154",'<g transform="rotate(12 50 50)"><rect x="22" y="15" width="56" height="70" rx="7" fill="#fffcde"/><path d="M32 36H68M32 48H68M32 60H53" stroke-width="4" stroke-linecap="round" stroke="#bb6944"/></g>'],
];

const marks = [brush, camera, headphones, listTodo, bookOpen, gamepad2, codeXml, wrench, penTool, film, music, notebook, leaf, puzzle, terminal, compass, palette, aperture, radio, calendar, telescope, dice5, code, clock];
const education = [trees, bird, notebookText, languages, earth, libraryBig, telescope, school, graduationCap, flaskConical];
const instruments = [audioLines, mic, drum, piano, cassetteTape, radio, guitar, audioWaveform, listMusic, slidersVertical, music, headphones];
const glyph = (path: string) => `<path transform="translate(21 21) scale(2.42)" d="${path}" fill="none" stroke="white" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`;
stamps.push(["#59c6ff","#176fc3",glyph(folder.o)]);
for (let i = 0; i < 96; i++) {
  const [from,to] = stamps[(i * 7 + Math.floor(i/8)) % 10];
  const shape = i % 3 === 0 ? '<circle cx="50" cy="50" r="43" fill="#061837" opacity=".17"/>' : '<path fill="#061837" opacity=".16" d="M0 75L100 24V100H0Z"/>';
  const variant = Math.floor(i / 8);
  const mark = i % 8 === 4 ? education[variant % education.length] : i % 8 === 2 ? instruments[variant] : marks[i % 24];
  stamps.push([from, to, shape + glyph(mark.o)]);
}

export const ICONS = stamps.map(([a,b,body])=>art(100,100,`
<defs><linearGradient id="bg" x1=".3" x2=".7" y2="1"><stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient></defs>
<rect width="100" height="100" fill="url(#bg)"/>${body}`));

export const COVERS = [
 art(400,160,`<rect width="400" height="160" fill="#ffe9be"/><g transform="rotate(-27 210 80)">${["#ea503e","#ffac2d","#269784","#194566"].map((c,i)=>`<rect x="${32+i*81}" y="-20" width="75" height="216" rx="38" fill="${c}"/>`).join("")}</g><circle cx="280" cy="60" r="37" fill="#ffeed0"/><path d="M0 107 Q129 50 203 114T400 54" fill="none" stroke="white" stroke-width="8"/>`),
 art(400,160,`<rect width="400" height="160" fill="#351748"/><g fill="none" stroke-width="4">${Array.from({length:14},(_,i)=>`<path d="M-10 ${132-i*6}C119 ${144-i*7} 162 ${-30+i*6} 225 ${30+i*6} S359 ${140-i*6} 416 ${59-i*4}" stroke="${i<5?"#fc648d":i<10?"#fbab77":"#ccaaff"}"/>`).join("")}</g>`),
 art(400,160,`<rect width="400" height="160" fill="#7ccbbb"/><circle cx="158" cy="52" r="34" fill="#fff5ba"/><path d="M0 160V98L108 63L184 100L303 39L400 89V160" fill="#379287"/><path d="M0 160V110L119 87L305 140L400 105V160" fill="#126259"/><path d="M0 160V72Q100 100 220 165" fill="#173c46"/>`),
];

// Two views from the fictional star guide. Every point and stroke is local.
const points = [[135,58],[269,38],[150,148],[199,135],[230,130],[121,245],[270,219],[91,72],[66,40],[330,89],[345,47]];
export const CHART = art(480,284,`
  <defs>
    <radialGradient id="night" cx="60%" cy="70%" r="70%"><stop stop-color="#384884"/><stop offset="1" stop-color="#0d102a"/></radialGradient>
    <radialGradient id="glow"><stop stop-color="#d3ecff"/><stop offset="1" stop-color="#4285ff" stop-opacity="0"/></radialGradient>
  </defs>
  <rect width="480" height="284" fill="url(#night)"/>
  <g transform="scale(.5 1)" fill="white">${stars}</g>
  <g fill="none" stroke="#a1b3ea" stroke-width=".6" opacity=".28">
    ${Array.from({length:8},(_,i)=>`<circle cx="207" cy="766" r="${535+i*45}"/><path d="M207 766L${i*89-86} 0"/>`).join("")}
  </g>
  <g transform="translate(40 0)">
    <path d="M66 40L91 72L135 58L269 38L330 89L345 47M135 58L150 148L121 245M150 148L199 135L230 130L269 38M230 130L270 219" fill="none" stroke="#accaff" stroke-width="1.4"/>
    ${points.map(([x,y],i)=>`<circle cx="${x}" cy="${y}" r="${i < 2 ? 24 : 13}" fill="url(#glow)"/><circle cx="${x}" cy="${y}" r="${i < 2 ? 4 : 3}" fill="${i===0 ? "#ffb677" : "#fff"}"/>`).join("")}
    <circle cx="135" cy="58" r="16" fill="none" stroke="#ffcd9d" stroke-dasharray="18 6"/>
  </g>
  <circle cx="432" cy="238" r="29" fill="#0e1736" stroke="#687591"/>
  <path d="M420 219L436 234L444 257L428 242Z" fill="#98b1ec"/><path d="M420 219L436 234L428 242Z" fill="#ff956f"/>`);

export const ECLIPSE = art(480,284,`
  <defs>
    <linearGradient id="sky" x2="0" y2="1"><stop stop-color="#170e37"/><stop offset=".55" stop-color="#944681"/><stop offset=".9" stop-color="#ffbc85"/></linearGradient>
    <radialGradient id="sun"><stop stop-color="#fffaf0"/><stop offset=".6" stop-color="#ffbd94"/><stop offset="1" stop-color="#ffaa80" stop-opacity="0"/></radialGradient>
  </defs>
  <rect width="480" height="284" fill="url(#sky)"/><g fill="#fff">${stars}</g>
  <circle cx="232" cy="104" r="100" fill="url(#sun)"/><circle cx="232" cy="104" r="60" fill="#fff9e8"/>
  <circle cx="229" cy="101" r="59" fill="#291735"/>
  <path d="M0 221Q250 -180 480 190" fill="none" stroke="#ffe3c9" stroke-dasharray="6 6"/>
  <path d="M0 284V164L130 220L215 188L283 220L426 151L480 177V284" fill="#803357"/>
  <path d="M0 284V226L126 165L305 238L481 181V284" fill="#452251"/>
  <path d="M0 284V195L170 247L289 227L380 185L437 208L480 170V284" fill="#17152e"/>
  <path d="M40 257H440" stroke="#bbc0dd"/>
  ${Array.from({length:25},(_,i)=>`<path d="M${40+i*16.67} 257v-${i%3===0?12:5}" stroke="#bbc0dd"/>`).join("")}
  <circle cx="271" cy="257" r="7" fill="#ffc69e"/>`);

// Illustrations for the generated listings, with paired views of a tool and its output.
const panel = (base: string, drawing: string) => art(480, 284, `<rect width="480" height="284" fill="${base}"/>${drawing}`);
const colors = ["#ff7850", "#ffcb56", "#57d0a4", "#9187ff", "#ef7dae"];
const repeat = (n: number, draw: (i: number) => string) => Array.from({ length:n }, (_,i)=>draw(i)).join("");
const scene = `
  <circle cx="324" cy="95" r="52" fill="#ffdfa0"/>
  <path d="M0 284V148L100 60L245 175L421 98L480 135V284" fill="#bc77a4"/>
  <path d="M0 284V85L221 188L331 123L480 197V284" fill="#7e497f"/>
  <path d="M0 284V180L158 147L323 216L480 115V284" fill="#323167"/>
  <path d="M250 227l30-65 30 65Z" fill="#fead63"/><path d="M250 227l30-65-8 65Z" fill="#ed7547"/>`;
const flowers = repeat(6,i=>`
  <g transform="translate(${90+(i%3)*150} ${76+Math.floor(i/3)*132}) rotate(${i*61})">
    ${repeat(7,k=>`<ellipse cx="0" cy="-32" rx="16" ry="30" transform="rotate(${k*360/7})" fill="${colors[i%5]}"/>`)}
    <circle r="22" fill="#172853"/><circle r="10" fill="#fff2ce"/>
  </g>`);
const timeline = repeat(3,i=>`<g transform="translate(26 ${30+i*81})">
  <rect width="428" height="64" rx="8" fill="${colors[(i+2)%5]}" fill-opacity=".22"/>
  ${repeat(106,j=>`<path d="M${j*4+4} 32v${Math.sin(j*.073+i)*(24*Math.cos(j*.17)+6)}" stroke="${colors[(i+2)%5]}" stroke-width="2"/>`)}
</g>`);
const codeView = repeat(12,i=>`<g transform="translate(42 ${32+i*20})">
  <circle r="3" fill="#7581a9"/>
  <path d="M${24+(i%4)*18} 0h${42+(i+1)%4*21}" stroke="${colors[i%5]}" stroke-width="7" stroke-linecap="round"/>
  <path d="M${200+i%4*16} 0h${30+(i*41)%120}" stroke="#9faad2" stroke-width="7" stroke-linecap="round"/>
</g>`);
const calendarView = repeat(28,i=>`<rect x="${35+i%7*60}" y="${28+Math.floor(i/7)*60}" width="51" height="51" rx="9" fill="${i%5===1 ? colors[i%3] : "#fff"}"/>`);
const pads = repeat(24,i=>`<rect x="${55+i%6*63}" y="${23+Math.floor(i/6)*61}" width="55" height="55" rx="10" fill="${colors[(i*7+Math.floor(i/3))%5]}" opacity="${i%7===2 ? 1 : .66}"/>`);
const levels = repeat(6,i=>`<g transform="translate(${64+i*70} 40)">
  <path d="M0 0v202" stroke="#ffffff" stroke-opacity=".3" stroke-width="7" stroke-linecap="round"/>
  <rect x="-20" y="${80+Math.sin(i*4)*60}" width="40" height="25" rx="6" fill="${colors[i%5]}"/>
</g>`);
const tasks = repeat(4,i=>`<g transform="translate(65 ${35+i*59})">
  <rect width="350" height="42" rx="9" fill="#fff"/>
  <circle cx="26" cy="21" r="10" fill="${colors[i]}"/>
  <path d="M52 21h${110+i%3*54}" stroke="#747786" stroke-width="8" stroke-linecap="round"/>
</g>`);

export const SCREENS = [
  [panel("#ffeace", flowers), panel("#162347", `<g transform="rotate(-22 240 142) scale(1.6) translate(-110 -55)">${flowers}</g>`)],
  [panel("#f59085", scene), panel("#f59085", `${scene}<rect x="91" y="56" width="298" height="172" fill="none" stroke="white" stroke-width="2"/><path d="M191 56v172M290 56v172M91 113H389M91 171H389" stroke="white" opacity=".62"/>`)],
  [panel("#221f39", `${timeline}<path d="M247 18V266" stroke="#ffcc74" stroke-width="3"/>`), panel("#182245", levels)],
  [panel("#cceae3", tasks), panel("#eee8d6", calendarView)],
  [panel("#f59085", scene), panel("#bde4cb", flowers)],
  [panel("#202046", pads), panel("#f59085", scene)],
  [panel("#171628", codeView), panel("#182245", `<g transform="translate(12 8) scale(.50 .95)">${codeView}</g><g transform="translate(241 8) scale(.50 .95)">${codeView}</g>`)],
  [panel("#182245", levels), panel("#d4d9f7", calendarView)],
];
