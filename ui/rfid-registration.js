/* Administrator-only V5 registration dashboard. All source data is rendered as plain text. */
const rfidRegistration=(()=>{
 let root=null,api=null,model=null,mode='main',selection='',query='',busy=false,pollTimer=null,operationError='',statusError=''
 const element=(tag,text='',cls='')=>{const e=document.createElement(tag);if(cls)e.className=cls;if(text!==undefined)e.textContent=text;return e}
 const button=(text,action,cls='soft')=>{const b=element('button',text,cls);b.type='button';b.onclick=action;return b}
 const isMainComplete=a=>a.slots.includes(1)&&a.slots.includes(2)
 function totals(items){
  const main=items.reduce((n,a)=>n+Number(a.slots.includes(1))+Number(a.slots.includes(2)),0)
  const extra=items.reduce((n,a)=>n+Number(a.slots.includes(3))+Number(a.slots.includes(4)),0)
  const complete=items.filter(isMainComplete).length
  return {apartments:items.length,main,extra,complete,remaining:items.length*2-main}
 }
 function target(items,kind,id){
  if(kind==='extra'){
   const a=items.find(x=>x.id===id)
   if(!a||!isMainComplete(a)||a.slots.includes(3)&&a.slots.includes(4))return null
   return {...a,slot:a.slots.includes(3)?4:3}
  }
  const a=items.find(x=>!isMainComplete(x))
  return a?{...a,slot:a.slots.includes(1)?2:1}:null
 }
 const addMetric=(grid,label,value,note='',tone='device')=>{const card=element('article','','rfid-metric');card.dataset.tone=tone;card.append(element('small',label),element('strong',String(value)),element('span',note,'muted'));grid.append(card)}
 function errorText(){return [operationError,statusError].filter(Boolean).join(' · ')}
 function errorElement(){const el=element('p',errorText(),'error');el.dataset.rfidError='';el.setAttribute('role','alert');return el}
 function reportError(err,status=false){if(status)statusError=String(err);else operationError=String(err);if(root?.isConnected){const el=root.querySelector('[data-rfid-error]');if(el)el.textContent=errorText()}}
 async function reload(force=false){
  if(!root?.isConnected||busy)return
  const current=root
  try{const data=await api.call('rfidRegistrationStatus');if(current!==root||!current.isConnected)return;const changed=JSON.stringify(model)!==JSON.stringify(data)||!!statusError;model=data;statusError='';if(force||changed||!root.querySelector('.rfid-title'))paint()}catch(err){if(current===root&&current.isConnected)reportError(err,true)}
 }
 async function execute(fn){if(busy)return;busy=true;try{await fn();operationError=''}catch(err){reportError(err)}finally{busy=false;await reload(true)}}
 function stopPolling(){clearTimeout(pollTimer);pollTimer=null}
 async function poll(){
  if(!root?.isConnected){stopPolling();try{await api?.call('rfidCaptureStop')}catch(_){};return}
  if(!model?.capture?.running)return
  try{
   const capture=await api.call('rfidCapturePoll')
   if(!root?.isConnected){stopPolling();return}
   const changedRunning=!!model.capture?.running!==!!capture.running
   model.capture=capture
   if(changedRunning)paint()
   const el=root.querySelector('[data-rfid-live]')
   if(el)el.textContent=capture.last?'Son UID: '+capture.last+(capture.recorded?' · qəbul reyestrinə yazılıb':''):'Yeni kart gözlənilir'
   if(capture.running)pollTimer=setTimeout(poll,1000)
  }catch(err){stopPolling();reportError(err);await reload()}
 }
 function paint(){
  if(!root?.isConnected||!model)return
  const items=(model.apartments||[]).slice().sort((a,b)=>a.code.localeCompare(b.code))
  const t=totals(items),next=target(items,mode,selection)
  const oldContent=root.querySelector(".rfid-content"),scrollTop=oldContent?.scrollTop||0,scrollLeft=oldContent?.scrollLeft||0,oldJournal=root.querySelector(".rfid-journal"),journalTop=oldJournal?.scrollTop||0;
  const focused=document.activeElement?.closest("#rfidRegistration input[type=search]"),caret=focused?.selectionStart;root.replaceChildren()
  const title=element('div','','rfid-title')
  const titleText=element('div');titleText.append(element('h2','RFID kart qeydiyyatı'),element('p','Gənclər şəhəri · Administrator paneli','muted'))
  const actions=element('div','','actions')
  actions.append(button('V5 Excel reyestrini seç',()=>execute(api.onSource)),button('Yenilə',()=>execute(()=>api.call('refresh'))))
  title.append(titleText,actions);root.append(title)
  if(!model.sourceConfigured)root.append(element('p','V5 mənbəyi seçilməyib. Aşağıdakı göstəricilər yalnız cari yerli bazaya aiddir.','rfid-notice'))
  const metrics=element('div','','rfid-metrics')
  addMetric(metrics,'Tamamlanan mənzil',t.complete+' / '+t.apartments,'2 əsas kart tamamlanıb','success')
  addMetric(metrics,'Əsas sakin kartları',t.main+' / '+t.apartments*2,'Qalan: '+t.remaining,'device')
  addMetric(metrics,'Əlavə kartlar',t.extra,'3-cü və 4-cü kartlar','info')
  addMetric(metrics,'Admin kartları',model.adminCards??'—',model.sourceConfigured?'V5 mənbə göstəricisi':'Yerli arxivdəki admin kartları','people')
  root.append(metrics,element('h3','Bloklar üzrə icra'))
  const blocks=element('div','','rfid-blocks')
  for(const b of 'ABCDEF'){
   const data=totals(items.filter(a=>a.block===b))
   const box=element('article','','rfid-block')
   box.append(element('h3','Blok '+b),element('strong',data.complete+' / '+data.apartments+' mənzil'),element('small',data.main+' / '+data.apartments*2+' əsas kart · '+data.extra+' əlavə'))
   const pr=element('progress');pr.max=Math.max(1,data.apartments*2);pr.value=data.main;pr.setAttribute('aria-label','Blok '+b+' əsas kart icrası');box.append(pr);blocks.append(box)
  }
  root.append(blocks)
  const content=element('div','','rfid-content');root.append(content);const body=element('div','','rfid-registration-body')
  const task=element('article','','rfid-task')
  task.append(element('h3','Qeydiyyat rejimi'))
  const modes=element('div','','actions')
  modes.append(button('Əsas kartlar · 1/2',()=>{mode='main';selection='';query='';paint()},mode==='main'?'primary':'soft'),button('Əlavə kartlar · 3/4',()=>{mode='extra';selection='';paint()},mode==='extra'?'primary':'soft'))
  task.append(modes)
  if(mode==='extra'){
   const label=element('label','Mənzil seçimi')
   const input=element('input');input.type='search';input.placeholder='Mənzil kodu və ya sakin adı';input.value=query
   const select=element('select');select.setAttribute('aria-label','Əlavə kart üçün mənzil')
   const fill=()=>{
    select.replaceChildren(element('option','Mənzil seçin'));select.firstChild.value=''
    for(const a of items.filter(a=>isMainComplete(a)&&!(a.slots.includes(3)&&a.slots.includes(4))&&((a.code+' '+a.name).toLocaleLowerCase('az').includes(query.toLocaleLowerCase('az'))))){
     const o=element('option',a.code+' · '+(a.name||'Sakin adı yoxdur'));o.value=a.id;select.append(o)
    }
    select.value=selection
   }
   input.oninput=()=>{query=input.value;fill()}
   select.onchange=()=>{selection=select.value;paint()}
   label.append(input,select);fill();task.append(label)
  }
  task.append(element('h3',mode==='main'?'Növbəti mənzil':'Seçilmiş mənzil'))
  if(next){
   const identity=element('div','','rfid-target');identity.append(element('strong',next.code),element('span','Blok '+next.block+' · Kart '+next.slot+(mode==='main'?'/2':'/4')),element('small',next.name||'Sakin adı yoxdur'))
   task.append(identity,element('h4','Təsdiqlənmiş giriş qrupları'),element('p',next.groups||'Mənbədən giriş qrupları təsdiqlənməyib.'))
  }else task.append(element('p',mode==='main'?'Cari reyestrdə növbəti natamam mənzil yoxdur.':'İki əsas kartı tamamlanmış mənzil seçin.'))
  task.append(element('p','Fiziki giriş qeydiyyatı V5-də təsdiqlənəndən sonra yerli reyestr yenilənir. Qəbul edilmiş UID özü-özünə giriş icazəsi almır.','muted'))
  const systems=element('article','','rfid-task')
  systems.append(element('h3','Sistem vəziyyəti'),element('p',model.sourceConfigured?'V5 Excel · seçilib və yoxlanılır':'V5 Excel · mənbə yoxdur'),element('p','Rahat Bina / BAS-IP Link · V5 təsdiqi tələb olunur'),element('p',model.sourceTime?'Son sinxron: '+azDate.timestamp(model.sourceTime):'Son sinxron: —'))
  const live=element('p',model.capture?.last?'Son UID: '+model.capture.last:'Yerli oxuyucu jurnalı: gözlənilir');live.dataset.rfidLive=''
  const controls=element('div','','actions')
  const start=button('Yerli oxunuşu başlat',()=>execute(async()=>{model.capture=await api.call('rfidCaptureStart',{autoRecord:true});stopPolling();pollTimer=setTimeout(poll,1000)}))
  const stop=button('Dayandır',()=>execute(async()=>{stopPolling();await api.call('rfidCaptureStop')}))
  start.disabled=!!model.capture?.running;stop.disabled=!model.capture?.running
  controls.append(start,stop,button('Qəbul reyestri Excel',()=>execute(async()=>{const path=await api.call('rfidCaptureExport');api.notify('Fayl saxlandı: '+path)})))
  const error=errorElement()
  systems.append(live,controls,error);body.append(task,systems);content.append(body)
  content.append(element('h3','Son təsdiqlənmiş əməliyyatlar'))
  if(!model.log?.length)content.append(element('p','Təsdiqlənmiş jurnal qeydi yoxdur.','muted'))
  else {
   const wrap=element('div','','scroll rfid-journal'),table=element('table'),head=element('thead'),h=element('tr'),tbody=element('tbody')
   for(const txt of ['Tarix','Mənzil','Kart sırası','UID'])h.append(element('th',txt));head.append(h)
   for(const row of model.log){const tr=element('tr');for(const value of [azDate.display(row.time),row.code,row.slot,row.uid])tr.append(element('td',String(value??'—')));tbody.append(tr)}
   table.dataset.tableKey='local:rfidLog';table.append(head,tbody);wrap.append(table);content.append(wrap);wrap.scrollTop=journalTop
  }
  content.scrollTop=scrollTop;content.scrollLeft=scrollLeft;if(focused){const input=root.querySelector("input[type=search]");if(input){input.focus({preventScroll:true});if(caret!==null&&caret!==undefined)input.setSelectionRange(caret,caret)}}
 }
 function mount(el,bridge){if(!el)return;root=el;api=bridge;root.append(element('p','Reyestr yüklənir…','muted'),errorElement());reload()}
 return {mount,reload,totals,target}
})()
if(typeof module!=='undefined')module.exports=rfidRegistration