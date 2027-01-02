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
 function scopeUnits(units,scope={}){return units.filter(r=>(!scope.complex||String(r[2]||'').trim()===scope.complex)&&(!scope.building||String(r[3]||'').trim()===scope.building)&&(!scope.block||String(r[4]||'').trim()===scope.block))}
 const scopeValues=(units,i)=>[...new Set(units.map(r=>String(r[i]||'').trim()).filter(Boolean))].sort((a,b)=>a.localeCompare(b,'az',{numeric:true}))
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
 function table(headers,rows,empty){const block=el('div',undefined,'report-table');if(!rows.length){block.append(el('p',empty||'Məlumat yoxdur','muted table-empty-message'),el('small','Məlumat əlavə edildikdə burada görünəcək.','muted'));return block};const t=el('table'),head=el('thead'),row=el('tr');headers.forEach(h=>row.append(el('th',h)));head.append(row);const body=el('tbody');for(const values of rows){const tr=el('tr');for(const v of values)tr.append(el('td',v));body.append(tr)}t.append(head,body);block.append(t);globalThis.tableMenu?.mountCompactTable(block);return block}
 function panel(title,note,child){const p=el('article',undefined,'report-panel');p.append(heading(title,note),child);return p}
 function bars(entries){const box=el('div',undefined,'report-bars'),max=Math.max(1,...entries.map(x=>Math.abs(x[1])));if(!entries.length)box.append(el('p','Bu dövrdə əməliyyat yoxdur','muted'));for(const [name,value] of entries){const row=el('div',undefined,'report-bar'),progress=el('progress');progress.max=max;progress.value=Math.abs(value);progress.setAttribute('aria-label',String(name));row.append(el('span',name),progress,el('strong',fmt(value)));box.append(row)}return box}
 const svgNode=(tag,attrs={})=>{const e=document.createElementNS('http://www.w3.org/2000/svg',tag);for(const [key,value] of Object.entries(attrs))e.setAttribute(key,String(value));return e}
 function trend(bills,payments){
  const months=new Map()
  for(const [rows,amount,date,kind] of [[bills,6,4,'billed'],[payments.filter(active),3,4,'paid']])for(const row of rows){const key=String(row[date]||'').slice(0,7);if(!/^\d{4}-\d{2}$/.test(key))continue;const v=months.get(key)||{billed:0,paid:0};v[kind]+=Number(row[amount])||0;months.set(key,v)}
  const entries=[...months].sort(([a],[b])=>a.localeCompare(b)).slice(-6),box=el('div',undefined,'portfolio-trend')
  if(!entries.length){box.append(el('div','Yerli uçotda qrafik üçün əməliyyat yoxdur.','portfolio-empty'));return box}
  const chart=svgNode('svg',{viewBox:'0 0 540 210',role:'img','aria-label':'Yerli aylıq faktura və aktiv ödənişlərin müqayisəsi'}),max=Math.max(1,...entries.flatMap(([,v])=>[v.billed,v.paid])),x=i=>76+(entries.length===1?216:i*432/(entries.length-1)),y=v=>170-145*Math.max(0,v)/max
  for(const n of [0,.25,.5,.75,1]){chart.append(svgNode('line',{x1:74,x2:518,y1:y(max*n),y2:y(max*n),class:'chart-grid'}));const tick=svgNode('text',{x:70,y:y(max*n)-4,'text-anchor':'end',class:'chart-label'});tick.textContent=new Intl.NumberFormat('az-AZ',{notation:'compact',maximumFractionDigits:1}).format(max*n/100);chart.append(tick)}
  for(const kind of ['billed','paid']){const pts=entries.map(([,v],i)=>[x(i),y(v[kind])]);if(pts.length>1){let path='M'+pts[0].join(' ');for(let i=1;i<pts.length;i++){const [x0,y0]=pts[i-1],[x1,y1]=pts[i],mid=(x0+x1)/2;path+=' C'+mid+' '+y0+' '+mid+' '+y1+' '+x1+' '+y1}chart.append(svgNode('path',{d:path,class:'chart-series '+kind,fill:'none'}))};pts.forEach(([cx,cy],i)=>{const point=svgNode('circle',{cx,cy,r:4,class:'chart-point '+kind});const title=svgNode('title');title.textContent=entries[i][0]+': '+fmt(entries[i][1][kind]);point.append(title);chart.append(point)})}
  entries.forEach(([m],i)=>{const t=svgNode('text',{x:x(i),y:193,'text-anchor':'middle',class:'chart-label'});t.textContent=azDate.display(m);chart.append(t)})
  box.append(chart);const legend=el('div',undefined,'chart-legend');legend.append(el('span','● Fakturalar','legend-billed'),el('span','● Ödənişlər','legend-paid'));box.append(legend);return box
 }
 function propertyStatus(units){
  const counts=new Map();for(const row of units){const label=String(row[9]||'').trim()||'Qeyd edilməyib';counts.set(label,(counts.get(label)||0)+1)}
  const rows=[...counts].sort((a,b)=>b[1]-a[1]),wrap=el('div',undefined,'portfolio-status')
  if(!units.length){wrap.append(el('div','Əmlak qeydi yoxdur.','portfolio-empty'));return wrap}
  const chart=svgNode('svg',{viewBox:'0 0 120 120',role:'img','aria-label':'Əmlakların qeyd edilmiş vəziyyətlər üzrə bölgüsü'});let offset=0;const circumference=2*Math.PI*42
  const shades=['chart-accent','chart-green','chart-amber','chart-purple','chart-muted'];const legend=el('div',undefined,'status-legend')
  rows.forEach(([label,count],i)=>{const length=circumference*count/units.length,cls=shades[Math.min(i,shades.length-1)],seg=svgNode('circle',{cx:60,cy:60,r:42,fill:'none','stroke-width':13,'stroke-dasharray':length+' '+(circumference-length),'stroke-dashoffset':-offset,transform:'rotate(-90 60 60)',class:cls});offset+=length;const title=svgNode('title');title.textContent=label+': '+count;seg.append(title);chart.append(seg);const item=el('div',undefined,cls);item.append(el('span',label),el('strong',count+' · '+Math.round(100*count/units.length)+'%'));legend.append(item)})
  const total=svgNode('text',{x:60,y:57,'text-anchor':'middle',class:'chart-total'});total.textContent=String(units.length);const caption=svgNode('text',{x:60,y:73,'text-anchor':'middle',class:'chart-label'});caption.textContent='Əmlak';chart.append(total,caption);wrap.append(chart,legend);return wrap
 }
 function overview(box,{data,snap,can,visible,scopeState={complex:"",building:"",block:""},onScopeChange}){
  const allUnits=data.u||[],allBills=data.b||[],allPayments=data.p||[]
  const names=can('units')?[...new Set(allUnits.map(r=>String(r[2]||'').trim()).filter(Boolean))].sort((a,b)=>a.localeCompare(b,'az')):[]
  function draw(){
   const scope=can('units')?scopeState:{complex:'',building:'',block:''}
   const activeScope=Boolean(scope.complex||scope.building||scope.block)
   const units=scopeUnits(allUnits,scope),ids=new Set(units.map(r=>String(r[0])))
   const bills=activeScope?allBills.filter(r=>ids.has(String(r[1]))):allBills,payments=activeScope?allPayments.filter(r=>ids.has(String(r[2]))):allPayments
   const local=period(bills,payments,'0000-01-01','9999-12-31'),groups=buildings(units,bills,payments)
   box.classList.add('company-dashboard')
   const masthead=hero(activeScope?[scope.complex,scope.building,scope.block].filter(Boolean).join(' / '):'Şirkət icmalı',activeScope?'Seçilmiş sahənin yerli uçot göstəriciləri.':'İcazəli komplekslərin ümumi göstəriciləri.')
   if(can('units')){
    const tools=el('div',undefined,'dashboard-scope scope-control-grid'),inComplex=scopeUnits(allUnits,{complex:scope.complex}),inBuilding=scopeUnits(inComplex,{building:scope.building})
    function add(key,labelText,allText,values){const label=el('label',labelText),select=el('select');select.setAttribute('aria-label',labelText+' seçimi');const all=el('option',allText);all.value='';select.append(all);values.forEach(n=>{const o=el('option',n);o.value=n;select.append(o)});select.value=scope[key]||'';select.onchange=()=>{scope[key]=values.includes(select.value)?select.value:'';if(key==='complex'){scope.building='';scope.block=''}else if(key==='building')scope.block='';draw();onScopeChange?.()};label.append(select);tools.append(label)}
    add('complex','Kompleks','Bütün komplekslər',names)
    add('building','Bina','Bütün binalar',scopeValues(inComplex,3))
    add('block','Blok','Bütün bloklar',scopeValues(inBuilding,4))
    masthead.append(tools)
   }
   box.replaceChildren(masthead)
   const kpis=[]
   if(can('units'))kpis.push(['Mənzil / əmlak',units.length],['Kompleks / MTK',new Set(units.map(r=>r[2]).filter(Boolean)).size],['Bloklar',new Set(units.map(r=>JSON.stringify([r[2],r[3],r[4]]))).size])
   if(can('report'))kpis.push(['Yerli fakturalar',bills.length],['Yerli ödəniş',fmt(local.paid)],['Yerli borc',fmt(sum(bills,8))])
   if(kpis.length)box.append(heading('Əsas göstəricilər'),metrics(kpis))
   const analytics=el('div',undefined,'portfolio-analytics')
   if(can('report')&&(bills.length||payments.some(active)))analytics.append(panel('Yerli maliyyə dinamikası','Son 6 əməliyyat ayı · fakturalar və aktiv ödənişlər',trend(bills,payments)))
   if(can('units')&&units.length){
    const recorded=units.some(r=>String(r[9]||'').trim())
    if(recorded)analytics.append(panel('Əmlak vəziyyəti','Yerli reyestrdə qeyd edilmiş vəziyyətlər',propertyStatus(units)))
    else{const rows=el('div',undefined,'dashboard-breakdown'),max=Math.max(1,...groups.map(g=>g.units));for(const g of groups){const row=el('div',undefined,'dashboard-breakdown-row'),bar=el('progress');bar.max=max;bar.value=g.units;bar.setAttribute('aria-label',g.complex+' / '+g.building+' / '+g.block);row.append(el('span',[g.complex,g.building,g.block].filter(v=>v!=='—').join(' / ')),bar,el('strong',g.units));rows.append(row)}analytics.append(panel('Bloklar üzrə əmlak','Yerli reyestrdə faktiki əmlak sayı',rows))}
   }
   if(analytics.children.length)box.append(analytics)
   if(can('units'))box.append(panel('Kompleks, bina və blok üzrə','Yerli mənzil reyestri',table(can('report')?['Kompleks / MTK','Bina','Blok','Mənzil','Hesablanıb','Ödənib','Borc']:['Kompleks / MTK','Bina','Blok','Mənzil'],groups.map(g=>can('report')?[g.complex,g.building,g.block,g.units,fmt(g.billed),fmt(g.allocated),fmt(g.due)]:[g.complex,g.building,g.block,g.units]),'Yerli mənzil reyestri boşdur.')))
   if(!activeScope&&snap?.counts){const c=snap.counts,counts=['Sakin hesabları','RFID kartları','Admin kartları','Əlavə RFID kartları','Cihazlar','Giriş qrupları'].filter(k=>Object.hasOwn(c,k)).map(k=>[k,c[k]]);if(counts.length)box.append(heading('Reyestr və infrastruktur · arxiv','Portal/Excel arxivində icazəli mənbə qeydlərinin sayı.'),metrics(counts))}
   if(!activeScope&&snap?.stats){const s=snap.stats,m=snap.match||{},received=Number(s['Ödənib']||0),billed=Number(s['Hesablanıb']||0)
    box.append(heading('Portal tarixçəsi','Mənbə tarixi: '+azDate.timestamp(snap.time)+' · Arxiv göstəriciləri yerli uçotla birləşdirilmir.'),metrics([['Arxiv fakturaları',snap.counts.Fakturalar??'—'],['Hesablanıb',fmt(billed)],['Ödənib',fmt(received)],['Borc',fmt(s['Qalıq'])],['Açıq fakturalar',s['Açıq faktura']??'—'],['Borclu əmlak',snap.counts.Borclar??'—'],['Yığım',billed?(100*received/billed).toFixed(2)+'%':'—']]))
    if(m.exact!==undefined)box.append(panel('Tutuşdurma','Əlaqəsiz qeydlər ümumi arxiv məbləğlərinə daxildir.',el('p',m.exact+' / '+(snap.counts.Borclar??'—')+' borc sətri uyğundur. Əlaqəsiz faktura: '+(m.invoices?.[3]??'—')+' · '+fmt(m.invoices?.[2])+' qalıq; əməliyyat: '+(m.payments??'—')+' · '+fmt(m.gross))))
   }

  }
  draw()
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
 const api={monthBounds,period,buildings,scopeUnits,scopeValues,overview,month,archiveMonth,archiveMonthTotals}
 if(typeof module==='object'&&module.exports)module.exports=api;else root.reporting=api
})(globalThis)