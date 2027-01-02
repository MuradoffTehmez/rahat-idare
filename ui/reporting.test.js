const assert=require('node:assert/strict')
const fs=require('node:fs')
const report=require('./reporting.js')
const unit=(id,complex,building,block)=>[id,'demo',complex,building,block]
const bill=(id,unit,day,total,paid)=>[id,unit,'service','2027-01',day,'2027-01-31',total,paid,total-paid]
const payment=(id,unit,day,amount,status,method)=>[id,'demo',unit,amount,day,status,'Mədaxil',method]
const u=[unit('u1','A','1','A'),unit('u2','A','1','A'),unit('u3','B','1','A')]
const b=[bill(1,'u1','2026-12-30',3000,2000),bill(2,'u1','2027-01-01',5000,2000),bill(3,'u2','2027-01-31',3500,0),bill(4,'u3','2027-02-01',2000,0)]
const p=[payment(1,'u1','2026-12-31',2000,'Aktiv','Bank'),payment(2,'u1','2027-01-02',2000,'Aktiv','Bank'),payment(3,'u2','2027-01-31',1000,'Aktiv','Nağd'),payment(4,'u2','2027-01-31',900,'Ləğv','Nağd')]
let result=report.period(b,p,'2027-01-01','2027-01-31')
assert.equal(result.opening,1000);assert.equal(result.billed,8500);assert.equal(result.paid,3000);assert.equal(result.closing,6500);assert.equal(result.currentDue,6500);assert.equal(result.invoiceCount,2);assert.equal(result.paymentCount,2);assert.deepEqual(result.methods,[['Bank',2000],['Nağd',1000]])
const g=report.buildings(u,b,p);assert.equal(g.length,2);assert.equal(g[0].units,2);assert.equal(g[0].billed,11500);assert.equal(g[0].received,5000);assert.equal(g[1].units,1);assert.equal(g[1].due,2000)
assert.equal(report.period([],[],'2027-01-01','2027-01-31').closing,0)
assert.equal(report.buildings([],[],[]).length,0)
const source=fs.readFileSync(__dirname+'/reporting.js','utf8'),app=fs.readFileSync(__dirname+'/app.js','utf8'),rfid=fs.readFileSync(__dirname+'/rfid-registration.js','utf8')
assert(!source.includes('innerHTML'));assert(source.includes('textContent=String(value)'));assert(app.includes("['Sistem',['a','about']]"));assert(app.includes('settings-subnav'));assert(app.includes('reporting.archiveMonth'))
assert(rfid.includes('JSON.stringify(model)!==JSON.stringify(data)'));assert(rfid.includes('content.scrollTop=scrollTop'))
console.log('Company grouping, month-end dates, cancelled payments, safe text, settings navigation and RFID scroll tests passed')
assert.deepEqual(report.monthBounds('2027-01-02',-1),{from:'2026-12-01',to:'2026-12-31'})
assert.deepEqual(report.monthBounds('2024-02-14'),{from:'2024-02-01',to:'2024-02-29'})
assert.deepEqual(report.monthBounds('2027-01-02',0,true),{from:'2027-01-01',to:'2027-01-02'})
assert(app.includes('function monthFilters')&&app.includes('selectMonthRange'))

const css=fs.readFileSync(__dirname+'/style.css','utf8');assert(css.includes('.rfid-content{display:flex;flex-direction:column;gap:9px;flex:1;min-height:0;overflow:hidden}'));assert(css.includes('.rfid-journal{flex:1 1 0;min-height:0;max-height:none!important;overflow:auto'))

async function archivePerformance(){
 const snap={counts:{Fakturalar:30000,Mədaxil:40000}}
 const params={from:'2026-12-01',to:'2026-12-31',block:'A',snap}
 const calls=[]
 const call=async(op,args)=>{assert.equal(op,'query');calls.push(args);return {total:40000,sums:{Hesablanib:9000},rows:[['not cached']]}}
 const pageResult=Promise.resolve({req:{...params,kind:'Mədaxil',query:'',missing:false},res:{total:40000,sums:{Alış:3000},rows:[['not cached']]}})
 const totals=await report.archiveMonthTotals({call,...params,pageResult})
 assert.equal(calls.length,1,'initial unfiltered page reuses its totals')
 assert.equal(calls[0].kind,'Fakturalar')
 assert.equal(totals[1].total,40000)
 assert(!('rows' in totals[1]))
 for(let n=0;n<30;n++)await report.archiveMonthTotals({call,...params})
 assert.equal(calls.length,1,'paging and searching do not recalculate whole-period totals')
 await report.archiveMonthTotals({call,...params,block:'B'})
 assert.equal(calls.length,3,'block change recalculates both totals')
 await report.archiveMonthTotals({call,...params,snap:{...snap}})
 assert.equal(calls.length,5,'refresh or login invalidates cached totals')
 const filtered={req:{...params,kind:'Mədaxil',query:'sample',missing:false},res:{total:1,sums:{Alış:1}}}
 const fresh=await report.archiveMonthTotals({call,...params,snap:{...snap},pageResult:filtered})
 assert.equal(fresh[1].total,40000,'filtered page cannot replace whole-period totals')
 assert.equal(calls.length,7)
 const retry={...params,snap:{...snap}};let failed=true
 const flaky=async()=>{if(failed)throw Error('temporary');return {total:1,sums:{}}}
 await assert.rejects(report.archiveMonthTotals({...retry,call:flaky}))
 failed=false;assert.equal((await report.archiveMonthTotals({...retry,call:flaky}))[0].total,1)
 assert(app.includes('size>200')&&app.includes('financeUi.isFinancial(tab)||tab==="r"'))
 assert(app.includes('queueArchiveFill()')&&app.includes('generation!==fillGeneration'))
 console.log('Month-end performance: scoped summary reuse, snapshot invalidation, row cap, filtered totals and retry passed')
}
archivePerformance().catch(e=>{console.error(e);process.exitCode=1})
async function rfidCaptureControls(){
 const registration=require('./rfid-registration.js')
 class Element{
  constructor(tag){this.tagName=tag;this.className='';this.textContent='';this.children=[];this.dataset={};this.isConnected=true;this.disabled=false}
  append(...items){this.children.push(...items)}
  replaceChildren(...items){this.children=items}
  setAttribute(){}
  querySelector(selector){if(selector.startsWith('.'))return this.find(e=>e.className.split(' ').includes(selector.slice(1)));return null}
  find(fn){if(fn(this))return this;for(const child of this.children){const found=child.find(fn);if(found)return found}return null}
 }
 global.document={createElement:tag=>new Element(tag),activeElement:null}
 const root=new Element('div');let capture={running:false,last:''}
 const api={call:async op=>{if(op==='rfidCaptureStart'){capture={running:true,last:''};return {...capture}}if(op==='rfidCaptureStop'){capture={running:false,last:''};return null}if(op==='rfidRegistrationStatus')return {apartments:[],log:[],capture:{...capture},sourceConfigured:false};throw Error(op)},notify(){},onSource:async()=>{}}
 registration.mount(root,api);await new Promise(resolve=>setImmediate(resolve))
 const start=()=>root.find(e=>e.tagName==='button'&&e.textContent==='Yerli oxunuşu başlat')
 const stop=()=>root.find(e=>e.tagName==='button'&&e.textContent==='Dayandır')
 assert(start()&&!start().disabled&&stop().disabled)
 await start().onclick();assert(start().disabled&&!stop().disabled,'start changes rendered controls even when status equals updated model')
 await stop().onclick();assert(!start().disabled&&stop().disabled,'stop restores rendered controls')
 delete global.document
 console.log('RFID capture start/stop controls passed with mocked reader')
}
rfidCaptureControls().catch(e=>{console.error(e);process.exitCode=1})
assert(app.includes("snap?.archiveLatestDay"))
const scopeRows=[unit('1','C1','Bina 1','A'),unit('2','C2','Bina 1','A'),unit('3','C1','Bina 2','A')]
assert.deepEqual(report.scopeUnits(scopeRows,{complex:'C1',building:'Bina 1',block:'A'}).map(r=>r[0]),['1'])
assert.deepEqual(report.scopeValues(report.scopeUnits(scopeRows,{complex:'C1'}),3),['Bina 1','Bina 2'])
console.log('Compound complex/building/block filter disambiguates duplicate block labels')
// A scope choice survives an overview remount (including print re-render), and only its own rows are shown.
const originalDocument=global.document,originalDate=global.azDate,originalFinance=global.financeUi
class FixtureNode {
 constructor(tag){this.tag=tag;this.children=[];this.attributes={};this.dataset={};this.className='';this.value='';this._text='';this.classList={add:()=>{}}}
 set textContent(v){this._text=String(v);this.children=[]}
 get textContent(){return this._text+this.children.map(c=>c.textContent).join('')}
 append(...nodes){this.children.push(...nodes)}
 replaceChildren(...nodes){this.children=[...nodes];this._text=''}
 setAttribute(k,v){this.attributes[k]=String(v)}
}
const descendants=n=>[n,...n.children.flatMap(descendants)]
const complexCells=box=>descendants(box).filter(n=>n.tag==='tr'&&n.children[0]?.tag==='td').map(n=>n.children[0].textContent)
try{
 global.document={createElement:tag=>new FixtureNode(tag),createElementNS:(_,tag)=>new FixtureNode(tag)}
 global.azDate={display:x=>x,timestamp:x=>String(x)}
 global.financeUi={amount:v=>String(v),cardClass:()=>''}
 let scopeState={complex:'',building:'',block:''},caption='',box=new FixtureNode('div')
 const fixture={data:{u,b,p},snap:null,can:()=>true,visible:()=>true,scopeState,onScopeChange:()=>{caption=scopeState.complex||'Bütün komplekslər'}}
 report.overview(box,fixture)
 const select=descendants(box).find(n=>n.tag==='select')
 select.value='B';select.onchange()
 assert.equal(scopeState.complex,'B');assert.equal(caption,'B')
 assert.deepEqual(complexCells(box),['B'],'scope must hide A records')
 box=new FixtureNode('div');report.overview(box,fixture)
 assert.equal(descendants(box).find(n=>n.tag==='select').value,'B','print remount preserves selected scope')
 assert.equal(caption,'B','print caption uses selected complex')
 assert.deepEqual(complexCells(box),['B'],'remount must hide A records')
 box=new FixtureNode('div');report.overview(box,{...fixture,can:()=>false})
 assert(!descendants(box).find(n=>n.tag==='select'),'unauthorized scope selection is hidden')
 assert(app.includes('scopeState:localScope')&&app.includes("scopeLabel():block)||'Bütün komplekslər'"))
}finally{global.document=originalDocument;global.azDate=originalDate;global.financeUi=originalFinance}
console.log('Complex selection persists through remount; selected print caption and access reset passed')
