// What a launcher does all day, measured: calculating, small files, helper programs, talk between its processes, pictures.
const {app, BrowserWindow, ipcMain} = require('electron'), fs = require('fs'), {spawnSync} = require('child_process')
const time = work => { const t = process.hrtime(); work(); const d = process.hrtime(t); return Math.round(d[0] * 1e3 + d[1] / 1e6) }
const calculate = () => { let found = 0; for (let n = 2; n < 400000; n++) { let i = 2; for (; i * i <= n; i++) if (n % i === 0) break; if (i * i > n) found++ } if (found !== 33860) throw Error('wrong: ' + found) }
const files = () => { const dir = fs.mkdtempSync('/tmp/files-'); for (let i = 0; i < 4000; i++) fs.writeFileSync(`${dir}/${i}`, 'text ' + i); for (let i = 0; i < 4000; i++) { fs.statSync(`${dir}/${i}`); if (fs.readFileSync(`${dir}/${i}`, 'utf8') !== 'text ' + i) throw Error('wrong') } for (let i = 0; i < 4000; i++) fs.unlinkSync(`${dir}/${i}`) }
const helpers = () => { for (let i = 0; i < 50; i++) if (spawnSync('/bin/true').status !== 0) throw Error('no helper') }
app.on('ready', () => {
  const w = new BrowserWindow({width: 900, height: 600})
  ipcMain.on('ping', (e, x) => { e.returnValue = x + 1 })
  ipcMain.on('told', (e, told) => { console.log('MEASURED ' + JSON.stringify(Object.assign({calculate: time(calculate), files: time(files), helpers: time(helpers)}, told))); app.quit() })
  w.webContents.on('crashed', () => { console.log('the page crashed'); app.exit(9) })
  w.loadURL('file://' + __dirname + '/page.html')
})
