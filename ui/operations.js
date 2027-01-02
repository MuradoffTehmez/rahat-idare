;(function(root){
'use strict'
const node=(tag,text='',cls='')=>{const e=document.createElement(tag);e.textContent=String(text);if(cls)e.className=cls;return e}
const fmt=n=>Number(n||0).toLocaleString('az-AZ')
const stamp=n=>Number(n)>0?azDate.epoch(Number(n)):'—'
const size=n=>(Number(n||0)/1048576).toLocaleString('az-AZ',{maximumFractionDigits:2})+' MB'
function btn(label,action,value='',cls='soft'){const b=node('button',label,cls);b.type='button';b.dataset.a=action;b.dataset.v=value;return b}
function metrics(items){const grid=node('div','','cards ops-cards');for(const [label,value,cls] of items){const card=node('article',label,cls||'');card.append(node('strong',value));grid.append(card)}return grid}
function heading(title,description,actions){const card=node('article','','ops-heading'),text=node('div');text.append(node('h3',title),node('p',description));card.append(text);const bar=node('div','','actions');bar.append(...actions);card.append(bar);return card}
function quality(box,data){
 const items=data.checks||[],failed=items.filter(x=>x.count>0),issues=items.reduce((n,x)=>n+Number(x.count),0)
 box.replaceChildren(heading('Məlumat keyfiyyəti və diaqnostika','Nəticələr yerli bazadan oxunur. Məlumatlar avtomatik dəyişdirilmir.',[btn('Yenidən yoxla','opsReload'),btn('Ehtiyat nüsxə','nav','db')]),
 metrics([['Yoxlamalar',items.length],['Nöqsanlı kateqoriya',failed.length,failed.length?'outflow':'inflow'],['Tapıntı sayı',issues,issues?'outflow':'inflow'],['Baza bütövlüyü',data.integrity?'Uyğundur':'Problem var',data.integrity?'inflow':'outflow'],['Sınaq müddəti',fmt(data.elapsedMs)+' ms'],['Açıq faktura',fmt(data.outstanding)],['Mühasibat qalığı',fmt(data.balance/100)+' ₼']]))
 const panel=node('article','','ops-panel'),toolbar=node('div','','ops-filter'),search=node('input');search.placeholder='Kateqoriya və ya qeyd ID-si';search.type='search'
 const status=node('select');for(const [value,label] of [['all','Bütün yoxlamalar'],['issues','Yalnız tapıntılar'],['ok','Uğurlu yoxlamalar']]){const o=node('option',label);o.value=value;status.append(o)}
 toolbar.append(search,status);panel.append(toolbar)
 const results=node('div','','ops-results');panel.append(results);box.append(panel)
 function draw(){const q=search.value.trim().toLocaleLowerCase('az');results.replaceChildren();for(const r of items.filter(x=>(status.value==='all'||(status.value==='issues'?x.count>0:x.count===0))&&[x.title,...(x.sample||[])].join(' ').toLocaleLowerCase('az').includes(q))){
  const row=node('div','','ops-row'),detail=node('div');detail.append(node('strong',r.title),node('small',Number(r.count)>0?'Nümunə ID: '+(r.sample||[]).slice(0,100).map(x=>x??'Boş').join(', '):'Tapıntı yoxdur'))
  row.append(detail,node('span',fmt(r.count),r.count?'ops-warning':'ops-ok'),btn('Bölməni aç','qualityNav',r.section));results.append(row)
 }if(!results.children.length)results.append(node('p','Nəticə tapılmadı.'))}
 search.oninput=draw;status.onchange=draw;draw()
}
function integration(box,data,conflict=''){
 const src=data.source||{},cap=data.capture||{},state={current:'Mənbə ilə uyğun',changed:'Yeni dəyişiklik var',missing:'Fayl tapılmadı',unconfigured:'Seçilməyib'}[src.state]||'Naməlum'
 box.replaceChildren(heading('RFID və inteqrasiya mərkəzi','Yalnız seçdiyiniz yerli V5 Excel və RFID jurnal mənbələri izlənilir.',[btn('Excel mənbəyi seç','source'),btn('İndi sinxronlaşdır','syncNow'),btn('Yenilə','opsReload')]),
 metrics([['Excel mənbəyi',state,src.state==='current'?'inflow':''],['Yerli qeydiyyat kartları',fmt(data.cards)],['Jurnal qəbulu',fmt(data.intake)],['Jurnal oxunuşu',cap.running?'Aktiv':'Dayanıb'],['Son mənbə dəyişikliyi',stamp(src.lastModified)],['Son qəbul',data.lastIntake?azDate.timestampSeconds(data.lastIntake):'—']]))
 const list=node('div','','ops-panels')
 list.append(heading('V5 Expo / Excel','Fayl: '+(src.file||'Seçilməyib')+(conflict?' · Son sinxronizasiya xətası: '+conflict:''),[btn('Excel seç','source'),btn('RFID qeydiyyatı','nav','rc')]))
 list.append(heading('Yerli RFID jurnalı',cap.autoRecord?'Avtomatik qəbul aktivdir.':'UID qəbulu administrator panelindən başladılır.',[btn('Jurnal oxunuşu','rfidCaptureOpen'),btn('Kart qeydiyyatı','nav','rc'),btn('Kart reyestri','nav','rf')]))
 list.append(heading('Fiziki cihaz və şəbəkə','Avadanlığın canlı bağlantısı bu paneldən yoxlanılmayıb. Yerli jurnalın fəaliyyəti fiziki cihazın onlayn olduğunu təsdiqləmir.',[btn('İnfrastruktur','nav','infra')]))
 box.append(list)
}
function system(box,data,admin){
 box.replaceChildren(heading('Sistem və texniki dəstək','Proqram məlumatı, yeniləmələr, texniki sənədlər və məxfilik qorunan diaqnostika.',[btn('Proqram haqqında','nav','about'),btn('Buraxılışlar','productLink','releases'),btn('Yardım / Wiki','productLink','wiki'),btn('Dəstək sorğusu','productLink','issues')]))
 if(admin&&data){
 const panel=node('article','','ops-panel');panel.append(node('h3','Yerli diaqnostika'))
 const info=[['Versiya',data.version],['Əməliyyat sistemi',data.platform],['Arxitektura',data.architecture],[data.databaseEngine||'SQLite',data.databaseVersion||data.sqlite],['Baza bütövlüyü',data.integrity?'Uyğundur':'Problem var'],['Baza ölçüsü',size(data.databaseBytes)],['Arxiv sayı',fmt(data.archiveCount)],['Son nüsxə',stamp(data.lastSuccess)],['Yoxlama müddəti',fmt(data.checkMs)+' ms'],['İş rejimi','Oflayn · yerli']]
 panel.append(metrics(info))
 const report=node('textarea');report.readOnly=true;report.rows=7;report.value=info.map(([k,v])=>k+': '+v).join('\n');report.setAttribute('aria-label','Məxfi məlumat olmayan texniki hesabat')
 const copy=node('button','Hesabatı seç / kopyala','soft');copy.type='button';copy.onclick=async()=>{report.focus();report.select();try{await navigator.clipboard.writeText(report.value);copy.textContent='Kopyalandı'}catch(_){copy.textContent='Seçildi — Ctrl+C'}};panel.append(node('p','Hesabatda şəxsi məlumat, fayl yolu, kart UID-si və şifrə göstərilmir.'),report,copy,btn('Yenidən yoxla','opsReload'));box.append(panel)
 }else box.append(heading('Əlaqə və sənədlər','Naşir, müəllif və dəstək nömrələri Proqram haqqında bölməsindədir. Sistem diaqnostikası yalnız administrator üçündür.',[btn('Proqram haqqında','nav','about')]))
}
root.operationsCenter={quality,integration,system}
})(globalThis)
