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
