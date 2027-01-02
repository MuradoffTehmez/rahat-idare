const assert=require('node:assert/strict')
const vm=require('node:vm')
const fs=require('node:fs')
const listeners={}
let selected=null, prevented=false
const make=(tag)=>({tag,isConnected:true,matches(s){return s.split(',').includes(tag)},closest(s){return s.split(',').includes(tag)?this:null}})
const doc={activeElement:make('body'),addEventListener(n,f){(listeners[n]??=[]).push(f)},createRange(){return {selectNodeContents(el){this.target=el}}}}
const sel={anchorNode:null,removeAllRanges(){selected=null},addRange(r){selected=r.target}}
vm.runInNewContext(fs.readFileSync(__dirname+'/controls.js','utf8'),{document:doc,window:{getSelection:()=>sel}})
const hit=(el)=>listeners.pointerdown[0]({target:el})
const ctrl=(key='a')=>{prevented=false;for(const f of listeners.keydown)f({target:doc.activeElement,key,ctrlKey:true,preventDefault(){prevented=true}})}
const value=make('dd')
hit(value);ctrl();assert(prevented);assert.equal(selected,value)
const cell=make('td')
hit(cell);ctrl();assert.equal(selected,cell)
const input=make('input')
doc.activeElement=input;hit(input);selected=null;ctrl();assert(!prevented);assert.equal(selected,null)
doc.activeElement=make('textarea');ctrl();assert(!prevented)
doc.activeElement=make('body');hit(doc.activeElement);selected=null;ctrl();assert(prevented);assert.equal(selected,null)
hit(value);value.isConnected=false;ctrl();assert.equal(selected,null)
ctrl('c');assert(!prevented)
console.log('Scoped Ctrl+A tests passed')
const context=(target)=>{
 let blocked=false
 listeners.contextmenu[0]({target,preventDefault(){blocked=true}})
 return blocked
}
assert(context(make('body')))
assert(context(make('dd')))
assert(context(make('td')))
assert(!context(make('textarea')))
assert(!context({closest:s=>s.includes('input:not')?{}:null}))
assert(!context({closest:()=>null,isContentEditable:true}))
console.log('Scoped right-click menu tests passed')
function selectRange(anchor,focus){
 selected='native'
 Object.assign(sel,{anchorNode:anchor,focusNode:focus,isCollapsed:false})
 listeners.selectionchange[0]()
 return selected
}
const p1=make('dd'),p2=make('dd')
assert.equal(selectRange(p1,p1),'native')
assert.equal(selectRange(p1,p2),null)
assert.equal(selectRange(make('body'),make('body')),null)
assert.equal(selectRange(make('body'),p1),null)
const editor={isContentEditable:true,closest:()=>editor}
assert.equal(selectRange(editor,editor),'native')
console.log('Single-value selection boundary tests passed')
// The app viewport must not bounce or become a second scrolling surface.
const css=fs.readFileSync(__dirname+'/style.css','utf8');
assert.match(css,/html,body\{height:100%;overflow:hidden;overscroll-behavior:none\}/);
assert.match(css,/main>section:not\(\.login\)\{[^}]*overflow-y:auto;overscroll-behavior:none/);
assert.match(css,/\.scroll\{max-width:100%;[^}]*overscroll-behavior:none/);
assert.match(css,/main:has\(>aside\)\{display:grid;grid-template-rows:auto minmax\(0,1fr\)/);
console.log('Fixed viewport and internal scroll boundary rules passed');

const Finance=require('./finance.js')
assert.equal(Finance.amount(12.34),(12.34).toLocaleString('az-AZ',{minimumFractionDigits:2,maximumFractionDigits:2}))
for(const [label,expected] of [['Ödənib','paid'],['Qalıq','owed'],['Hesablanıb','neutral'],['Alış · Tamamlandı','paid'],['Geri qaytarma','owed'],['Çıxarış','owed'],['Metod · Bank','neutral'],['Fərq','difference']])assert.equal(Finance.cardClass(label,'15,00 ₼'),expected)
assert.equal(Finance.cardClass('Fərq','0,00 ₼'),'paid')
const financeUnits=Array.from({length:456},(_,i)=>[i,'U'+i,0,0,'A',0,0,0,0,0,'Owner',''])
const financeBills=Array.from({length:4801},(_,i)=>[i,i%456,0,0,'2027-01-01',i%2?'2027-02-20':'2027-02-01',3500,i%3?1500:3500,i%3?2000:0])
function priorDebtRows(units,bills){
 return units.map(r=>{let l=bills.filter(x=>x[1]===r[0]),o=l.filter(x=>x[8]);return [r[0],r[1],r[4],r[11]||r[10],o.map(x=>x[5]).sort()[0],o.length,...[6,7,8].map(i=>l.reduce((a,b)=>a+b[i],0))]}).filter(r=>r[8])
}
const oldStart=performance.now(),expectedDebt=priorDebtRows(financeUnits,financeBills),oldMs=performance.now()-oldStart
const newStart=performance.now(),actualDebt=Finance.debtRows(financeUnits,financeBills),newMs=performance.now()-newStart
assert.deepEqual(actualDebt,expectedDebt)
assert.deepEqual(Finance.debtRows(financeUnits,[]),[])
console.log('Finance semantics and 4,801 synthetic invoices: equivalent balances; prior '+oldMs.toFixed(2)+' ms, grouped '+newMs.toFixed(2)+' ms')

assert(Finance.isFinancial('b')&&Finance.isFinancial('p')&&Finance.isFinancial('d')&&Finance.isFinancial('t'))
assert(!Finance.isFinancial('a')&&!Finance.isFinancial('u'))
assert.equal(Finance.cardClass('Alış • Uğursuz','45,00 ₼'),'difference')
assert.match(css,/section\{\s*display:flex;flex-direction:column;overflow:hidden;padding-bottom:12px/)
assert.match(css,/:is\(#results,#auditPage\)\{\s*display:flex;flex-direction:column;flex:1 1 0;min-height:0/)
assert.match(css,/flex:1 1 0;min-height:0;max-height:none!important;margin-bottom:0;overflow:auto/)
for(const tab of ['t','b','p','d','z','u','rf','infra','h'])assert(Finance.isTableWorkspace(tab))
for(const tab of ['o','r','a','about','rc'])assert(!Finance.isTableWorkspace(tab))
assert.match(css,/main\[data-table-workspace\]:not\(\[data-printing\]\)/)
console.log('Shared table toolbar, summary, table and pager layout rules passed')
const Settings=require('./settings.js')
assert.equal(Settings.roleLabel('admin'),'Administrator')
assert.equal(Settings.statusLabel(2),'Bloklanmış')
assert.equal(Settings.fullName({first:'A',last:'B',username:'X'}),'A B')
assert(!Settings.validAvatar('data:image/svg+xml;base64,AAAA'))
assert(Settings.validAvatar('data:image/jpeg;base64,/9j/AAAA'))
const ownProfile=Settings.profileFields({username:'demo',first:'<script>',title:'Auditor',role:'reviewer',avatar:''},false)
assert(ownProfile.includes('&lt;script&gt;')&&ownProfile.includes('readonly')&&!ownProfile.includes('name="role"'))
const mock={name:'demo',role:'reviewer',admin:false,btn:(a,t)=>'<button>'+t+'</button>',appearance:'',backup:'',transfer:'',rfid:'',audit:false}
assert(!Settings.render(mock).includes('Administrator əlavə et'))
const adminSettings=Settings.render({...mock,admin:true,role:'admin',audit:true})
assert(adminSettings.includes('Hesablar və rollar')&&!adminSettings.includes('Administrator əlavə et'))
assert(!adminSettings.includes('Ümumi audit'))
const unsafeProfile={name:'<img src=x onerror=alert(1)>',profile:{first:'<img src=x onerror=alert(1)>',title:'<svg onload=alert(1)>',avatar:'data:image/svg+xml;base64,AAAA'}}
const settingsHtml=Settings.render({...mock,...unsafeProfile});assert(!settingsHtml.includes('onerror')&&!settingsHtml.includes('onload')&&!settingsHtml.includes('data:image/svg'));assert(settingsHtml.includes('data-settings-name'))
assert.match(Settings.staffCards([['demo','reviewer','','Demo',2,'','','A','B','Auditor']],'admin',mock.btn,{}),/Bloklanmış/)
console.log('Settings center, own-profile and account status tests passed')
assert.match(ownProfile,/data-avatar-file hidden/)
assert.match(ownProfile,/data-avatar-pick>Şəkil seç/)
assert.match(css,/form\[data-op="profileSave"\]\.?.*grid-template-columns:repeat\(2,minmax\(0,1fr\)\)/)
console.log('Profile photo picker and field alignment rules passed')
for(const [key,t] of Object.entries(Settings.templates)){assert.equal(Settings.roleTemplate('operator',t.rights),t.name);assert(!t.rights.includes('backup')&&!t.rights.includes('reveal'));assert(Settings.permissions(t.rights,{}).includes(t.name))}
assert.equal(Settings.roleTemplate('admin',[]),'Administrator')
assert.equal(Settings.roleTemplate('reviewer',[]),'Fərdi icazələr')
assert.deepEqual(Settings.normalizePreferences({density:'bad',zebra:'bad',rows:999}),Settings.preferenceDefaults)
assert.deepEqual(Settings.normalizePreferences({density:'compact',zebra:false,rows:80}),{density:'compact',zebra:false,rows:80})
assert.match(Settings.sessionHours(72),/value="72" selected/)
assert.match(Settings.staffCards([['demo','reviewer','','Demo',1,'','','A','B','Auditor',72]],'admin',mock.btn,{}),/72 saat/)
assert.match(Settings.staffCards([['demo','reviewer','','Demo',1,'','','A','B','Auditor',72]],'admin',mock.btn,{}),/Sessiyanı ləğv et/)
assert.deepEqual(require('./table-menu.js').validHidden([0,1,2,3,4,-1,0],3),[0,1])
console.log('Role templates, session settings and account-specific table preferences passed')
const employeeFields=Settings.newAccountFields(false,(k,t)=>'<label>'+k+'<input name="'+k+'"></label>',{})
const adminFields=Settings.newAccountFields(true,(k,t)=>'<label>'+k+'<input name="'+k+'"></label>',{})
assert(employeeFields.includes('permission-groups')&&!employeeFields.includes('<section class="permission-editor"'))
assert(!employeeFields.includes('<option value="admin">'))
assert(adminFields.includes('name="role" value="admin"')&&!adminFields.includes('name="right"'))
assert.match(Settings.render({...mock,appearance:'<button>Test</button>'}),/settings-tile settings-appearance/)
assert.match(css,/\.permission-editor\{margin:0;padding:0;width:100%/)
assert.match(css,/\.settings-dashboard>\.settings-appearance\{flex:1 0 100%/)
console.log('Compact account forms and full-width appearance controls passed')

const appSource=require('node:fs').readFileSync(require('node:path').join(__dirname,'app.js'),'utf8')
assert(appSource.includes("btn('addAdmin','Administrator əlavə et'")&&appSource.includes("securityPanel==='accounts'&&role==='admin'"))
assert(!appSource.includes('esc(block)')&&!appSource.includes("esc(block||'Bütün bloklar')"))
assert.match(appSource,/printBlock\.textContent=\(localScopePage\(\)\|\|tab===\x27o\x27\?scopeLabel\(\):block\)/)
assert.match(appSource,/reportBlock\.textContent=block\|\|/)
console.log('Block filter labels assigned through textContent')
assert.match(appSource,/!event\.isTrusted/)
assert.match(appSource,/call\('sessionTouch'\)/)
assert.match(appSource,/category:auditCategory/)
const staffView=Settings.staffCards([['demo','reviewer','','Demo',0,'','','A','B','Auditor',24]],'admin',mock.btn,{})
assert.match(staffView,/data-staff-status="0"/)
assert.match(staffView,/Deaktiv: 1/)
assert.match(Settings.render({...mock,audit:true}),/Təhlükəsizlik mərkəzi/)
assert.match(appSource,/function securityPage\(/)
assert.match(appSource,/securityPanel==='accounts'/)
assert.match(appSource,/event:securityEvent/)
assert.match(staffView,/Bu kompüterdə açıq deyil/)
console.log('Security timeline, trusted activity and staff filtering tests passed')
assert.match(appSource,/unitOptions=document\.createElement\(\x27datalist\x27\)/)
assert.match(appSource,/option\.textContent=String/)
assert.match(appSource,/hidden\.value=value;input\.value=azDate\.display\(value\)/)
assert.match(appSource,/reportFrom\.textContent=azDate\.display\(from\)/)
assert(!appSource.includes("esc(azDate.display(value))"))
console.log("DOM text and date fields security tests passed")

const opsSource=require("node:fs").readFileSync(require("node:path").join(__dirname,"operations.js"),"utf8")
assert.match(opsSource,/e\.textContent=String\(text\)/)
assert(!opsSource.includes("innerHTML"))
for(const page of ["quality","integrations","support"])assert(appSource.includes(page))
assert.match(appSource,/quality:role===\x27admin\x27,integrations:role===\x27admin\x27,support:true/)
console.log("Operations center uses DOM text and admin-only navigation")

assert.match(opsSource,/\x27qualityNav\x27,r.section/)
assert.match(appSource,/a===\x27qualityNav\x27&&role===\x27admin\x27.*local=true/)
console.log("Quality findings open local accounting views")

for(const config of [mock,{...mock,appearance:'<button>Test</button>'},{...mock,admin:true,appearance:'<button>Test</button>',transfer:'<button>Test</button>',backup:'<button>Test</button>',quality:true,audit:true}]){
 const html=Settings.render(config),numbers=[...html.matchAll(/class="settings-symbol" aria-hidden="true">(\d+)<\/span>/g)].map(m=>m[1]);assert.deepEqual(numbers,numbers.map((_,i)=>String(i+1).padStart(2,'0')));assert(numbers.length>=2);
 if(config.appearance)assert(html.indexOf('settings-tile settings-appearance')<html.indexOf('class="settings-tile"'));
}

assert(!css.includes('backdrop-filter:blur(22px)'))
assert(css.includes('.glass main>section>header{background:var(--bg);backdrop-filter:none;flex-shrink:0;overflow:visible}'))
console.log('Glass appearance keeps header opaque and disables nested compositor blur')

assert(css.includes('--glass-opacity,88%')&&css.includes('.glass-opacity input:disabled'))
const glassSource=require('node:fs').readFileSync(__dirname+'/app.js','utf8');const g=glassSource.slice(0,glassSource.indexOf('function applyGlassAmount'));const gv=require('node:vm');for(const [raw,expected] of [[null,12],['',12],['29',29],['-5',0],['99',35],['not-a-number',12]]){assert.equal(gv.runInNewContext(g+';glassAmount(raw)',{raw,localStorage:{getItem:()=>null}}),expected)}
console.log('Glass opacity validation and safe limits passed')

assert(css.includes('--button-tone:var(--action-tone,var(--card-tone,var(--category-tone,var(--section-tone,var(--tone-info)))))'))
assert(css.includes('var(--button-tone) 15%,var(--paper)')&&css.includes('var(--button-tone) 24%,var(--nav-bg)'))
assert(css.includes('.platform-menu button:nth-child(4),.platform-content[data-category="4"]{--category-tone:var(--ok)}'))
console.log('Semantic button hover tones and category inheritance rules passed')

assert(css.includes('button[data-a="kindTab"][data-v="Admin kartları"]')&&css.includes('button[data-a="kindTab"][data-v="Əlavə RFID kartları"]'))
assert(css.includes('main>section>header button[data-a="print"]{--action-tone:var(--tone-info);border-inline-start:4px solid var(--button-tone)}'))
console.log('Registry tabs and print button permanent semantic rails passed')
