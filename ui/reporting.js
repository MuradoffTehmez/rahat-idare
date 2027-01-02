/* Read-only management reports. Monetary values are integer cents; dynamic text uses DOM nodes. */
(function(root){
 const sum=(rows,i)=>rows.reduce((n,r)=>n+(Number.isFinite(Number(r[i]))?Number(r[i]):0),0)
 const active=r=>r[5]==='Aktiv'
 const inPeriod=(day,from,to)=>typeof day==='string'&&day>=from&&day<=to
 function monthBounds(day,offset=0,partial=false){
  if(!/^\d{4}-\d{2}-\d{2}$/.test(day))return {from:'',to:''}
  const [y,m]=day.split('-').map(Number);const d=new Date(0);d.setUTCFullYear(y,m-1+offset,1)
  const from=d.toISOString().slice(0,10);d.setUTCMonth(d.getUTCMonth()+1,0)
  return {from,to:partial&&offset===0?day:d.toISOString().slice(0,10)}
 }
 function period(bills,payments,from,to){
  const b=bills.filter(r=>inPeriod(r[4],from,to)),p=payments.filter(r=>active(r)&&inPeriod(r[4],from,to))
  const opening=sum(bills.filter(r=>r[4]<from),6)-sum(payments.filter(r=>active(r)&&r[4]<from),3)
  const billed=sum(b,6),paid=sum(p,3)
  const methods=Object.entries(p.reduce((a,r)=>{const k=String(r[7]||'Digər');a[k]=(a[k]||0)+Number(r[3]||0);return a},Object.create(null))).sort((a,b)=>b[1]-a[1])
  return {opening,billed,paid,closing:opening+billed-paid,invoiceCount:b.length,paymentCount:p.length,currentDue:sum(b,8),currentAllocated:sum(b,7),closedCount:b.filter(r=>Number(r[8])===0).length,openCount:b.filter(r=>Number(r[8])>0).length,methods,transactions:p}
 }
 function buildings(units,bills,payments){
  const groups=new Map(),byId=new Map()
  for(const u of units){const key=JSON.stringify([u[2]||'Təyin edilməyib',u[3]||'—',u[4]||'—'])
   if(!groups.has(key))groups.set(key,{complex:u[2]||'Təyin edilməyib',building:u[3]||'—',block:u[4]||'—',units:0,billed:0,allocated:0,due:0,received:0})
   const g=groups.get(key);g.units++;byId.set(u[0],g)
  }
  for(const b of bills){const g=byId.get(b[1]);if(g){g.billed+=Number(b[6]||0);g.allocated+=Number(b[7]||0);g.due+=Number(b[8]||0)}}
  for(const p of payments){const g=byId.get(p[2]);if(g&&active(p))g.received+=Number(p[3]||0)}
  return Array.from(groups.values()).sort((a,b)=>a.complex.localeCompare(b.complex,'az')||a.building.localeCompare(b.building,'az')||a.block.localeCompare(b.block,'az'))
 }
 const el=(tag,value,cls)=>{const n=document.createElement(tag);if(cls)n.className=cls;if(value!==undefined)n.textContent=String(value);return n}
 const fmt=v=>financeUi.amount(Number(v||0)/100)+' ₼'
 function hero(title,subtitle){const box=el('div',undefined,'report-hero');const left=el('div');left.append(el('small','CAHAN İNŞAAT MMC · RAHAT İDARƏ'),el('h2',title),el('p',subtitle));box.append(left,el('span','● Yerli idarəetmə','settings-badge'));return box}
 function heading(title,note){const h=el('div',undefined,'report-subheading');h.append(el('h3',title));if(note)h.append(el('p',note));return h}
 function metrics(entries){const box=el('div',undefined,'cards report-metrics');for(const [key,value] of entries){const item=el('article',undefined,financeUi.cardClass(key,value));item.append(el('span',key),el('strong',value));box.append(item)}return box}
 function table(headers,rows,empty){const block=el('div',undefined,'report-table');if(!rows.length){block.append(el('p',empty||'Məlumat yoxdur','muted'));return block};const t=el('table'),head=el('thead'),row=el('tr');headers.forEach(h=>row.append(el('th',h)));head.append(row);const body=el('tbody');for(const values of rows){const tr=el('tr');for(const v of values)tr.append(el('td',v));body.append(tr)}t.append(head,body);block.append(t);return block}
 function panel(title,note,child){const p=el('article',undefined,'report-panel');p.append(heading(title,note),child);return p}
 function bars(entries){const box=el('div',undefined,'report-bars'),max=Math.max(1,...entries.map(x=>Math.abs(x[1])));if(!entries.length)box.append(el('p','Bu dövrdə əməliyyat yoxdur','muted'));for(const [name,value] of entries){const row=el('div',undefined,'report-bar'),progress=el('progress');progress.max=max;progress.value=Math.abs(value);progress.setAttribute('aria-label',String(name));row.append(el('span',name),progress,el('strong',fmt(value)));box.append(row)}return box}
 function overview(box,{data,snap,can,visible}){
  const units=data.u||[],bills=data.b||[],payments=data.p||[],local=period(bills,payments,'0000-01-01','9999-12-31'),groups=buildings(units,bills,payments)
  box.replaceChildren(hero('Şirkət icmalı','Maliyyə, əmlak və infrastruktur göstəriciləri. Mənbələr ayrı təqdim edilir.'))
  const kpis=[]
  if(can('units'))kpis.push(['Mənzil / əmlak',units.length],['Kompleks / MTK',new Set(units.map(r=>r[2]).filter(Boolean)).size],['Bloklar',new Set(units.map(r=>JSON.stringify([r[2],r[3],r[4]]))).size])
  if(can('report'))kpis.push(['Yerli fakturalar',bills.length],['Yerli ödəniş',fmt(local.paid)],['Yerli borc',fmt(sum(bills,8))])
  if(kpis.length)box.append(metrics(kpis))
  if(snap?.counts){const c=snap.counts,counts=['Sakin hesabları','RFID kartları','Admin kartları','Əlavə RFID kartları','Cihazlar','Giriş qrupları'].filter(k=>Object.hasOwn(c,k)).map(k=>[k,c[k]]);if(counts.length)box.append(heading('Reyestr və infrastruktur','Portal/Excel arxivində icazəli mənbə qeydlərinin sayı.'),metrics(counts))}
  if(snap?.stats){const s=snap.stats,m=snap.match||{},received=Number(s['Ödənib']||0),billed=Number(s['Hesablanıb']||0)
   box.append(heading('Portal tarixçəsi','Mənbə tarixi: '+azDate.timestamp(snap.time)+' · Arxiv göstəriciləri yerli uçotla birləşdirilmir.'),metrics([['Arxiv fakturaları',snap.counts.Fakturalar??'—'],['Hesablanıb',fmt(billed)],['Ödənib',fmt(received)],['Borc',fmt(s['Qalıq'])],['Açıq fakturalar',s['Açıq faktura']??'—'],['Borclu əmlak',snap.counts.Borclar??'—'],['Yığım',billed?(100*received/billed).toFixed(2)+'%':'—']]))
   if(m.exact!==undefined)box.append(panel('Tutuşdurma','Əlaqəsiz qeydlər ümumi arxiv məbləğlərinə daxildir.',el('p',m.exact+' / '+(snap.counts.Borclar??'—')+' borc sətri uyğundur. Əlaqəsiz faktura: '+(m.invoices?.[3]??'—')+' · '+fmt(m.invoices?.[2])+' qalıq; əməliyyat: '+(m.payments??'—')+' · '+fmt(m.gross))))
  }
  if(can('units'))box.append(panel('Kompleks, bina və blok üzrə','Mövcud yerli mənzillər əsasında. Uydurma təşkilat məlumatı yoxdur.',table(can('report')?['Kompleks / MTK','Bina','Blok','Mənzil','Hesablanıb','Ödənib','Borc']:['Kompleks / MTK','Bina','Blok','Mənzil'],groups.map(g=>can('report')?[g.complex,g.building,g.block,g.units,fmt(g.billed),fmt(g.allocated),fmt(g.due)]:[g.complex,g.building,g.block,g.units]),'Yerli mənzil reyestri boşdur.')))
  const actions=el('div',undefined,'actions report-actions');for(const [key,label] of [['u','Mənzillər'],['r','Ay sonu'],['rf','RFID kartları'],['infra','İnfrastruktur'],['quality','Məlumat keyfiyyəti']])if(visible(key)){const b=el('button',label,'soft');b.type='button';b.dataset.a='nav';b.dataset.v=key;actions.append(b)}box.append(actions)
 }
 function month(box,{bills,payments,from,to,block}){
  box.replaceChildren(hero('Ay sonu · yerli uçot','Dövr: '+azDate.display(from)+' – '+azDate.display(to)+' · '+(block||'Bütün bloklar')))
  if(!from||!to||from>to){box.append(el('p','Tarix aralığını yoxlayın.','error'));return}
  const x=period(bills,payments,from,to)
  box.append(metrics([['Əvvəlki borc',fmt(x.opening)],['Dövrün fakturaları',fmt(x.billed)],['Mədaxil',fmt(x.paid)],['Dövr sonu borc',fmt(x.closing)],['Faktura sayı',x.invoiceCount],['Ödəniş sayı',x.paymentCount]]))
  const panels=el('div',undefined,'report-panels');panels.append(panel('Ödəniş üsulları','Yalnız aktiv ödənişlər.',bars(x.methods)),panel('Fakturaların cari vəziyyəti','Qalıq cari bölgü vəziyyətidir, tarixi bağlanış qalığı deyil.',metrics([['Cari ödənilmiş',fmt(x.currentAllocated)],['Cari qalıq',fmt(x.currentDue)],['Bağlı / açıq',x.closedCount+' / '+x.openCount],['Cari yığım',x.billed?(100*x.currentAllocated/x.billed).toFixed(1)+'%':'—']])));box.append(panels);const byMonth=new Map();for(const row of payments){if(!active(row)||typeof row[4]!=='string')continue;const key=row[4].slice(0,7);byMonth.set(key,(byMonth.get(key)||0)+Number(row[3]||0))}box.append(panel('Aylıq mədaxil','Son 6 aktiv ay, bütün seçilmiş əmlak üzrə.',bars(Array.from(byMonth).sort(([a],[b])=>a.localeCompare(b)).slice(-6).map(([m,v])=>[azDate.display(m),v]))))
  if(!x.invoiceCount&&!x.paymentCount)box.append(el('p','Seçilmiş dövrdə yerli əməliyyat yoxdur. Arxiv məlumatı ayrıca baxış rejimindədir.','report-notice'))
 }
 // Cache only totals for a snapshot and period, never the returned rows.
 // A new snapshot object (refresh or new login) starts with an empty cache.
 const archiveTotals=new WeakMap()
 async function archiveMonthTotals({call,from,to,block,snap,pageResult}){
  const page=await pageResult
  if(!snap||typeof snap!=='object')return [null,null]
  const key=JSON.stringify([from,to,block])
  let cache=archiveTotals.get(snap)
  if(!cache){cache=new Map();archiveTotals.set(snap,cache)}
  if(cache.has(key))return cache.get(key)
  const args={from,to,block,size:1}
  const read=async kind=>{
   if(!Object.hasOwn(snap.counts||{},kind))return null
   const req=page?.req
   const result=req?.kind===kind&&req.from===from&&req.to===to&&req.block===block&&!req.query&&!req.missing
    ?page.res:await call('query',{...args,kind})
   return {total:result.total,sums:result.sums}
  }
  const pending=Promise.all([read('Fakturalar'),read('Mədaxil')])
  cache.set(key,pending)
  if(cache.size>8)cache.delete(cache.keys().next().value)
  try{return await pending}catch(e){if(cache.get(key)===pending)cache.delete(key);throw e}
 }
 async function archiveMonth(box,{call,from,to,block,snap,pageResult}){
  box.replaceChildren(hero('Ay sonu hesabatı · arxiv','Dövr: '+azDate.display(from)+' – '+azDate.display(to)+' · '+(block||'Bütün bloklar')+' · Mənbə: '+azDate.timestamp(snap?.time)))
  if(!from||!to||from>to){box.append(el('p','Tarix aralığını yoxlayın.','error'));return}
  const loading=el('p','Hesabat hesablanır…','muted');box.append(loading)
  try{await pageResult;if(!box.isConnected)return;const [b,p]=await archiveMonthTotals({call,from,to,block,snap,pageResult});if(!box.isConnected)return;loading.remove()
   const entries=[];if(b)entries.push(['Faktura sayı',b.total],['Hesablanıb',fmt(b.sums['Hesablanıb'])],['Ödənib (cari)',fmt(b.sums['Ödənib'])],['Qalıq (cari)',fmt(b.sums['Qalıq'])]);if(p)entries.push(['Əməliyyat sayı',p.total]);box.append(metrics(entries))
   if(p){const panels=el('div',undefined,'report-panels month-panels');panels.append(panel('Ödəniş üsulları','Tamamlanmış alış əməliyyatları.',bars(Object.entries(p.sums).filter(([k])=>k.startsWith('Metod • ')).map(([k,v])=>[k.slice(8),v]))),panel('Əməliyyatların bölgüsü','Mənbədəki növ və status üzrə məbləğlər.',bars(Object.entries(p.sums).filter(([k])=>!k.startsWith('Metod • ')))));box.append(panels)}
   if(!b?.total&&!p?.total)box.append(el('p','Seçilmiş tarix aralığında arxiv əməliyyatı yoxdur.','muted'))
  }catch(e){if(box.isConnected)loading.textContent=String(e)}
 }
 const api={monthBounds,period,buildings,overview,month,archiveMonth,archiveMonthTotals}
 if(typeof module==='object'&&module.exports)module.exports=api;else root.reporting=api
})(globalThis)