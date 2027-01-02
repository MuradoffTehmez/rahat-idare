;(function(root){
'use strict'
const node=(tag,text='',cls='')=>{const el=document.createElement(tag);el.textContent=String(text);if(cls)el.className=cls;return el}
const bytes=n=>Number.isFinite(Number(n))?(Number(n)/1048576).toLocaleString('az-AZ',{minimumFractionDigits:2,maximumFractionDigits:2})+' MB':'—'
const stamp=n=>Number(n)>0?azDate.epoch(Number(n)):'—'
function mount(root,config){
 const {data,admin,api,reload,restore}=config
 const act=(label,handler,style='soft')=>{const b=node('button',label,style);b.type='button';b.onclick=async()=>{b.disabled=true;try{await handler()}catch(e){message.textContent=String(e);message.className='error'}finally{b.disabled=false}};return b}
 const message=node('p','','backup-message');message.setAttribute('role','status')
 root.replaceChildren()
 const stats=node('div','','cards backup-stats')
 for(const [title,value] of [['Baza ölçüsü',bytes(data.bytes)],['Ehtiyat nüsxələr',data.files.length],['Mənzillər',data.units],['Fakturalar',data.bills],['Ödənişlər',data.payments],['PDF sənədlər',data.documents]]){const c=node('article',title);c.append(node('strong',value));stats.append(c)}
 root.append(stats)
 const panel=node('article','','backup-panel'),head=node('div','','backup-heading'),title=node('div')
 title.append(node('h3','Məlumat bazası və ehtiyat nüsxə'),node('p','Yerli '+(data.databaseEngine||'SQLite')+' arxivləri məxfidir. Avtomatik nüsxələr silinmir.'))
 head.append(title,act('Bazanın bütövlüyünü yoxla',async()=>{await api('backupIntegrity');message.textContent='Baza bütövlük və maliyyə yoxlamasından keçdi.'}),act('Qovluğu aç',()=>api('backupOpenFolder')),act('Yeni ehtiyat nüsxə',async()=>{await api('backup');await reload()},'primary'))
 panel.append(head)
 if(admin){
  const settings=node('div','','backup-policy'),label=node('label','Avtomatik ehtiyat nüsxə'),select=node('select')
  for(const [value,text] of [[0,'Söndürülüb'],[24,'Hər 24 saat'],[72,'Hər 3 gün'],[168,'Hər 7 gün']]){const o=node('option',text);o.value=String(value);select.append(o)}
  select.value=String(data.hours);label.append(select)
  settings.append(label,act('Yadda saxla',async()=>{await api('backupPolicy',{hours:Number(select.value)});await reload()}),node('p','Son uğurlu nüsxə: '+stamp(data.lastSuccess)+' • Yalnız proqram işləyəndə.'));panel.append(settings)
 }
 panel.append(message);root.append(panel)
 const heading=node('h3','Mövcud arxivlər');root.append(heading)
 const sc=node('div','','scroll backup-list'),table=node('table'),thead=node('thead'),tr=node('tr')
 for(const h of ['Fayl','Tarix · Naxçıvan','Ölçü','Bütövlük','Əməliyyatlar'])tr.append(node('th',h))
 thead.append(tr);table.append(thead);const body=node('tbody')
 for(const f of data.files){const r=node('tr'),status=node('td','Yoxlanmayıb'),actions=node('td','','backup-row-actions')
  for(const v of [f.name,stamp(f.modified),bytes(f.bytes)])r.append(node('td',v))
  actions.append(act('Yoxla',async()=>{try{const result=await api('backupVerify',{name:f.name});status.textContent='Uyğundur';status.className='backup-ok';message.textContent='Mənzil: '+result.units+' · Faktura: '+result.bills+' · Ödəniş: '+result.payments+' · PDF: '+result.documents}catch(e){status.textContent='Uyğun deyil';status.className='error';throw e}}))
  if(admin)actions.append(act('Bərpa et',()=>restore(f)))
  r.append(status,actions);body.append(r)
 }
 table.append(body);sc.append(table);if(!data.files.length)sc.append(node('p','Hələ yerli ehtiyat nüsxə yoxdur.'));root.append(sc)
}
root.backupCenter={mount,bytes};if(typeof module==='object'&&module.exports)module.exports={bytes}
})(globalThis)
