//! The test pages, written to a folder and loaded as files. Each reports what it saw through
//! `document.title`, which reaches us as a title event: the probe's only channel back.

pub const CHART: &str = r##"<!doctype html><html><head><style>
html,body{margin:0;background:transparent;font:14px -apple-system,sans-serif}
.row{display:flex}
.c{width:64px;height:64px}
</style></head><body>
<div class="row">
<div class="c" style="background:#ff0000"></div><div class="c" style="background:#00ff00"></div>
<div class="c" style="background:#0000ff"></div><div class="c" style="background:#ffffff"></div>
<div class="c" style="background:#000000"></div><div class="c" style="background:#808080"></div>
<div class="c" style="background:#bc8f8f"></div><div class="c" style="background:#336699"></div>
</div>
<div class="row">
<div class="c" style="background:rgba(255,0,0,0.5)"></div><div class="c" style="background:rgba(0,0,255,0.25)"></div>
<div class="c" style="background:rgba(255,255,255,0.5)"></div><div class="c" style="background:rgba(0,0,0,0.5)"></div>
<div class="c" style="background:rgba(51,102,153,0.75)"></div><div class="c" style="background:transparent"></div>
</div>
<p style="background:#fff;margin:0;padding:8px">Colour chart: opaque row, translucent row over a transparent page.</p>
<script>document.title='chart'</script>
</body></html>"##;

pub const ANIMATE: &str = r##"<!doctype html><html><head><style>
body{margin:0;background:#fff;font:16px -apple-system,sans-serif}
.box{width:120px;height:120px;margin:60px;background:linear-gradient(45deg,#e33,#33e);animation:spin 1s linear infinite;border-radius:16px}
@keyframes spin{to{transform:rotate(360deg)}}
</style></head><body><div class="box"></div><div id="n">0</div>
<script>
let frames=0,last=performance.now();
function tick(t){frames++;document.getElementById('n').textContent=frames;
 if(t-last>=1000){document.title='fps:'+Math.round(frames*1000/(t-last));frames=0;last=t}
 requestAnimationFrame(tick)}
requestAnimationFrame(tick);
</script></body></html>"##;

/// Every pixel changes at every frame: what a film or a full-page animation costs to hand over.
pub const MOVING: &str = r##"<!doctype html><html><head><style>
html,body{margin:0;height:100%;overflow:hidden}
body{background:linear-gradient(90deg,#e33,#3b3,#33e,#e33);background-size:200% 100%;animation:slide 2s linear infinite;font:16px sans-serif}
@keyframes slide{to{background-position:-200% 0}}
</style></head><body><div id="n">0</div>
<script>
let frames=0,last=performance.now(),all=0;
function tick(t){frames++;document.getElementById('n').textContent=++all;
 if(t-last>=1000){document.title='fps:'+Math.round(frames*1000/(t-last));frames=0;last=t}
 requestAnimationFrame(tick)}
requestAnimationFrame(tick);
</script></body></html>"##;

pub const INPUT: &str = r##"<!doctype html><html><head><style>
body{margin:0;background:#fff;font:15px -apple-system,sans-serif}
#hot{width:200px;height:120px;background:#ddd;margin:20px}
#hot:hover{background:#4a4}
input{font-size:18px;margin:20px;width:300px}
a{display:block;margin:20px}
.tall{height:4000px;background:linear-gradient(#fff,#88f)}
</style></head><body>
<div id="hot">hover me</div>
<input id="field" placeholder="type here">
<select id="sel"><option>One</option><option>Two</option><option>Three</option><option>Four</option></select>
<a href="#x">a link (hand cursor)</a>
<div class="tall"></div>
<script>
let m=0,k=0,s=0;
document.getElementById('hot').addEventListener('mousemove',()=>{document.title='move:'+(++m)});
document.getElementById('field').addEventListener('input',e=>{document.title='key:'+(++k)+':'+e.target.value});
addEventListener('scroll',()=>{document.title='scroll:'+(++s)+':'+Math.round(scrollY)});
addEventListener('focusin',e=>{document.title='focus:'+e.target.id});
addEventListener('keydown',e=>{if(e.key==='Tab')document.title='tab'});
</script></body></html>"##;

pub const SMALL: &str = r##"<!doctype html><html><body style="font:15px sans-serif;margin:20px"><h1>Small page</h1><p>Hello.</p><script>document.title='small'</script></body></html>"##;

/// A heavy page: ten thousand styled rows, a canvas redrawn on load, and many shadows.
pub const HEAVY: &str = r##"<!doctype html><html><head><style>
body{margin:0;font:13px sans-serif}
.r{display:flex;gap:8px;padding:6px 10px;border-bottom:1px solid #eee;box-shadow:0 1px 2px rgba(0,0,0,.08)}
.r:nth-child(odd){background:#f6f6fa}
.b{width:12px;height:12px;border-radius:6px}
</style></head><body><canvas id="c" width="1200" height="300"></canvas><div id="list"></div>
<script>
const c=document.getElementById('c').getContext('2d');
for(let i=0;i<3000;i++){c.fillStyle=`hsl(${i%360},70%,50%)`;c.beginPath();c.arc(Math.random()*1200,Math.random()*300,4+Math.random()*10,0,7);c.fill()}
const l=document.getElementById('list');let h='';
for(let i=0;i<10000;i++){h+=`<div class="r"><span class="b" style="background:hsl(${i*7%360},60%,55%)"></span><b>Row ${i}</b><span>${'lorem ipsum dolor '.repeat(1+i%4)}</span></div>`}
l.innerHTML=h;document.title='heavy';
</script></body></html>"##;

/// Things at known places, for a picture at any scale: a field, a list and a block, each of one colour on
/// white. Every place times 1.25 or 1.75 is a whole pixel. The title says what the page saw.
pub const SCALES: &str = r##"<!doctype html><html><head><style>
html,body{margin:0;background:#fff}
input,select,div{position:absolute;left:20px;box-sizing:border-box;margin:0;border:0;padding:0;font:16px sans-serif}
input{top:20px;width:300px;height:32px;background:#0ff;outline:0}
select{top:100px;width:200px;height:32px;background:#ff0;appearance:none;outline:0}
div{left:40px;top:200px;width:120px;height:40px;background:#f0f}
</style></head><body><input id="field"><select id="list"><option>One</option><option>Two</option><option>Three</option></select><div id="block"></div>
<script>
addEventListener('click',e=>{document.title='click:'+e.target.id+':'+e.clientX+','+e.clientY});
const says=()=>'is:'+devicePixelRatio+':'+innerWidth+'x'+innerHeight;
const letter=()=>{const c=document.createElement('canvas').getContext('2d');c.font='16px sans-serif';return c.measureText('m').width};
document.title='ready';
</script></body></html>"##;

pub fn write(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for (n, s) in [("chart", CHART), ("animate", ANIMATE), ("moving", MOVING), ("input", INPUT), ("small", SMALL), ("heavy", HEAVY), ("scales", SCALES)] {
        std::fs::write(dir.join(format!("{n}.html")), s)?;
    }
    Ok(())
}
