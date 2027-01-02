function applyAppearance(value){
 document.documentElement.dataset.scale=['90','100','110','120','130'].includes(localStorage.fontScale)?localStorage.fontScale:'100'
 if(!['dark','matrix','blue'].includes(value))value=''
 document.body.className=value==='matrix'?'dark matrix':value
 localStorage.theme=value
 let glass=localStorage.glass==='1'&&!matchMedia('(forced-colors: active), (prefers-reduced-transparency: reduce)').matches
 document.body.classList.toggle('glass',glass);window.__TAURI__.core.invoke('appearance',{glass,dark:['matrix','dark'].includes(value)}).then(ok=>document.body.classList.toggle('native',glass&&ok)).catch(()=>{})
}
let tablePreferences={...settingsCenter.preferenceDefaults};
function applyTablePreferences(){tablePreferences=settingsCenter.loadPreferences(name);document.documentElement.dataset.density=tablePreferences.density;document.documentElement.dataset.zebra=tablePreferences.zebra?'1':'0';size=tablePreferences.rows;page=0}
function saveTablePreferences(value){tablePreferences=settingsCenter.savePreferences(name,value);applyTablePreferences();render()}
let myProfile=null;let grants=[],syncing=false,lastConflict='',staff=[]
const can=k=>role==='admin'||(!['audit','audit.export'].includes(k)&&grants.includes(k))
const descriptions={units:'Mənzillər',accounts:'Sakin hesabları',pdf:'PDF (hesablarla)',cards:'RFID baxış',payments:'Ödəniş tarixçəsi',pay:'Ödəniş yaz',invoice:'Tarif və faktura',reverse:'Ləğv',report:'Hesabat və maliyyə tarixçəsi',export:'İxrac və çap',audit:'Audit',settings:'Yerli görünüş sazlamaları',backup:'Tam baza arxivi • məxfi',edit:'Mənzil düzəlişi (mənzil və hesablarla)'}
const visible=k=>k==='rc'?role==='admin':available(k).length>0||(k==='rf'&&role==='admin')||({a:true,about:true,z:true,h:role==='admin',sec:role==='admin',db:can('backup'),quality:role==='admin',integrations:role==='admin',support:true,o:can('report'),r:can('report'),u:can('units'),b:can('invoice')||can('report'),t:can('invoice')||can('report'),p:can('payments')||can('report')||can('pay'),d:can('report')&&can('units')})[k]
async function tick(){
 if(role!=='admin'||syncing||!snap?.sync)return
 syncing=true
 try{
 let changed=await call('refresh')
 if(changed||lastConflict){snap=await call('snapshot');lastConflict='';if(['z','rf','a','o','r'].includes(tab)&&!dlg.open)render();if(tab==='rc')rfidRegistration.reload()}
 }catch(e){if(!lastConflict){lastConflict='Yenilənmə gözləyir • '+String(e);if(['z','rf','a','o'].includes(tab))render()}}
 finally{syncing=false}
}
setInterval(async()=>{
 if(!role)return
 try{
 let current=await call('me')
 if([...current].sort().join()!==[...grants].sort().join()){dlg.close();document.querySelectorAll('dialog.inspector').forEach(p=>{p.close();p.remove()});await call('logout');snap=null;role='';data={};staff=[];myProfile=null;await login();return}

 }catch(e){if(String(e).includes('SESSION_EXPIRED')||String(e).includes('Sessiya bağlanıb')||String(e).includes('Giriş tələb olunur')){dlg.close();document.querySelectorAll('dialog.inspector').forEach(p=>{p.close();p.remove()});try{await call('logout')}catch(_){};snap=null;grants=[];staff=[];data={};role=name='';myProfile=null;await login();}}
},30000)
// The V5 helper writes the verified workbook; only the administrator can mirror it.
setInterval(()=>{if(role==='admin')void tick()},1000)
function mirrorUI(){
 let m=snap?.sync
 return (lastConflict?'<p class="error">'+esc(lastConflict)+'</p>':'')+(m?'<details '+(tab==='a'?'open':'')+'><summary>RFID • '+m.full+' / '+m.total+' mənzil • '+m.cards+' sakin kartı + '+(snap.counts['Admin kartları']||0)+' admin kartı</summary><p>Son jurnal sətri üzrə mənzil ID '+esc(m.current)+' · İlk natamam ID '+esc(m.next||'yoxdur')+'</p><p>Son yenilənmə · '+esc(azDate.timestamp(m.time))+'<br>'+esc(m.path||'')+'</p>'+(role==='admin'?btn('syncNow','Yenilə'):'')+(tab==='a'&&role==='admin'?btn('approve','Təsdiqli istisna')+btn('enroll','İlkin kodları bağla'):'')+'</details>':'')
}
let isolated=false,registry=true,snap=null,kind='Fakturalar',onlyMissing=false
const brand='<img class="brand" src="brand.png" alt="Cahan İnşaat">'
const headings={
'Mənzillər':'ID|Kod|Blok|Mərtəbə|№|Sakin|Telefon|Kart|Vəziyyət|Giriş|İstifadəçi',
'Əmlaklar':'ID|Kod|Bina|Blok|Mərtəbə|№|Sahib|m²|Növ və status|RFID qeydi',
'Sakin hesabları':'ID|Kod|Ad|Soyad|Telefon|E-poçt|Rol|Qeyd|İstifadəçi|Uyğunluq',
'Hesab girişləri':'Açar|Kod|Kompleks|Bina|Blok|Mərtəbə|№|Ad|Soyad|İstifadəçi|Status|Sistem adı|Uyğunluq|Mənbə',
'Sakinlər':'Kod|Sakin|Telefon|İstifadəçi|Qeyd',
'RFID kartları':'Kod|Blok|Mərtəbə|№|Plan|Kart|Qalıq|Status|RFID 1|RFID 2|Giriş|Qeyd|Yoxlama|İcazə|Faktiki 1|Yoxlama 1|Faktiki 2|Yoxlama 2|Ümumi',
'Əlavə RFID kartları':'Kod|Sakin|Kart sırası|UID|Giriş səlahiyyətləri|Rahat Bina|BAS-IP Link|Tarix',
'Admin kartları':'№|Status|RFID|Təyinat|Qeyd|Yoxlama|Admin|İcazə|Faktiki|Nəticə',
'Cihazlar':'Blok|Yer|İnventar|Obyekt|Model|Ad|IP|MAC|Seriya|Protokol|Status|Framework|Firmware|Wiegand|SD|DHCP|Maska|Gateway|DNS|Wi-Fi|Wiegand (ilkin)|Wiegand (cari)|Format|Firewall|Qeyd',
'Giriş qrupları':'Blok|ID|Qrup|Obyekt|Say|Təyinat|Cihazlar',
'Sistem strukturu':'Ad|ID|Növ|İstifadəçi|Üst obyekt',
'Mərtəbələr':'Blok|Mərtəbə|Mənzil|Tamam|Qalan|Plan|Kart|İcra',
'Əməliyyat jurnalı':'Vaxt|Kod|Sakin|Sıra|Kart|İcazə|Portal|BAS-IP',
'Borclar':'ID|Kompleks|Bina|Mənzil|Status|Ad|Soyad|Telefon|Blok|Mərtəbə|Hesablanıb|Ödənib|Borc|Açıq|Cəmi',
'Fakturalar':'ID|№|Başlıq|Xidmət|Mənzil|Bina|Blok|Ad|Soyad|Balans|AZN|Ödənib|Qalıq|Status|Tarix|Son tarix|Ödəniş|Təsvir|İlkin|%|Endirim',
'Mədaxil':'ID|UUID|AZN|Növ|Status|Ad|Soyad|Email|Metod|Xidmət|Mənzil|Bina|Blok|Tarix|Ödəniş|Təsvir|Referans',
'Bölgü':'ID|UUID|AZN|Növ|Status|Ad|Soyad|Metod|Mənzil ID|Bina ID|Blok ID|Tarix|Təsvir|İstinad',
'Əlaqələr':'Əməliyyat ID|UUID|Tarix|AZN|Metod|Ödəyici|Mənzil ID|Faktura ID|№|Başlıq|Xidmət|Məbləğ|Bölgü',
'Hesabat':'A|B|C|D|E|F|G|H|I|J|K|L|M|N'}
const linked=k=>!['Xidmətlər','Admin kartları','Cihazlar','Giriş qrupları','Sistem strukturu','Mərtəbələr','Hesabat'].includes(k)
Object.assign(headings,{'Xidmətlər':'Xidmət|Faktura sayı|Cəmi ₼|Qalıq ₼','Tutuşdurma':'Portal|Hesablanıb|Fərq|Nəticə|Faktura|Mənbə'})
const modules={z:['Mənzillər','Əmlaklar','Sakinlər','Sakin hesabları','Hesab girişləri','Mərtəbələr'],rf:['RFID kartları','Əlavə RFID kartları','Admin kartları','Əməliyyat jurnalı'],infra:['Cihazlar','Giriş qrupları','Sistem strukturu'],b:['Fakturalar'],t:['Xidmətlər'],p:['Mədaxil'],d:['Borclar','Tutuşdurma'],r:['Mədaxil','Fakturalar','Hesabat']}
let local=false,back='',timer
const available=k=>(modules[k]||[]).filter(x=>snap?.counts?.[x]!=null)
const headers=k=>[...(linked(k)?['Mənzil ID','Evin kodu']:[]),...headings[k].split('|')]
function request(){return {kind,offset:page*size,size,query:search,missing:onlyMissing,...(tab==='r'?{from,to}:{}),block:linked(kind)?block:''}}
function matrix(k,result,profile=false){
 let h=headers(k)
 let keyCols={
 'Mənzillər':[0,1,4,5,6,7,8,10,12],
 'Əmlaklar':[0,1,4,5,6,7,8,9,10],
 'Sakin hesabları':[0,1,10,4,5,6,8,11],
 'Hesab girişləri':[0,1,11,9,10,12,14],
 'Sakinlər':[0,1,3,4,5,6],
 'RFID kartları':[0,1,3,4,5,10,11,9,20],
 'Admin kartları':[0,2,1,3,9],
 'Cihazlar':[0,1,3,4,5,6,10],
 'Giriş qrupları':[0,1,2,4,5],
 'Borclar':[0,1,12,13,14,15,16],
 'Fakturalar':[0,1,2,3,5,16,17,12,13,14,15],
 'Mədaxil':[0,1,2,16,7,8,4,5,6,10],
 'Əlaqələr':[0,1,9,10,11,14],
 'Əməliyyat jurnalı':[0,1,2,5,6,8,9]
 }[k]||h.map((_,j)=>j)
 let hidden=h.map((_,j)=>j).filter(j=>!keyCols.includes(j))
 return '<div class="scroll" tabindex="0"><table data-table-key="archive:'+esc(k)+'" class="'+(linked(k)?'linked':'')+'"><thead><tr>'+keyCols.map(j=>'<th>'+esc(h[j])+'</th>').join('')+(hidden.length?'<th>Ətraflı</th>':'')+'</tr></thead><tbody>'+result.rows.map(([i,c,r])=>{
 let row=linked(k)?[r[0],c,...r.slice(1)]:r
 if(!c&&['Mənzillər','Əmlaklar','Sakin hesabları','Hesab girişləri','Sakinlər','RFID kartları','Əməliyyat jurnalı'].includes(k))row[1]=row[h.indexOf('Kod')]
 return '<tr>'+keyCols.map(j=>{
 let x=row[j],value=esc(/^(Tarix|Ödəniş|Son tarix|Vaxt|Verilib|Dövr|Başlanğıc)$/i.test(h[j])?azDate.display(x):x)||'—'
 if(j===0&&linked(k)&&!profile&&x&&can('units'))value=btn('u',x,x,'link')
 if(j===11&&k==='Hesab girişləri')value+='<div class="credentials">'+(can('pdf')?(snap?.pdf?.includes(i)?btn('pdf','PDF',i):'<span>PDF əlavə edilməyib</span>'):'')+(r[0]&&can('reveal')?(snap?.initial?.includes(i)?btn('initial','İlkin kod',JSON.stringify([i,r[0]]),'secret'):'<span>İlkin kod təsdiqlənməyib</span>'):'')+'</div>'
 if(k==='RFID kartları'&&j===20&&snap?.sync?.exceptions?.includes(r[0]))value='Təsdiqli istisna • '+value
 if(j===2&&k==='Mədaxil')value+=' '+btn('allocation','Bölgü',r[1],'link')
 else if(j>1&&String(x??'').length>43&&k!=='Hesab girişləri')value=detailButton(k,h,row,[j])
 if(({Fakturalar:[12,13,14],Borclar:[12,13,14],Mədaxil:[4],Xidmətlər:[2,3]}[k]||[]).includes(j)){
  const raw=String(x??'').trim()
  if(/^-?\d+([.,]\d{1,2})?$/.test(raw))value='<span class="amount">'+financeUi.amount(Number(raw.replace(',','.')))+' ₼</span>'
 }
 return '<td data-search="'+esc(x??'')+'">'+value+'</td>'
 }).join('')+(hidden.length?'<td>'+detailButton(k,h,row,hidden)+'</td>':'')+'</tr>'
 }).join('')+'</tbody></table></div>'
}
function detailButton(k,h,row,indices){
 const pairs=indices.filter(j=>!['ID','Kod'].includes(h[j])||row[j]!==row[h[j]==='ID'?0:1]).map(j=>[h[j],row[j]])
 return btn('rowinfo','Bax',JSON.stringify([k,row[0],pairs]),'soft')
}
async function detailsPanel(a,v){
 const panel=document.createElement('dialog')
 panel.className='inspector'
 panel.innerHTML='<button type="button" class="dismiss" aria-label="Bağla">×</button><h2></h2><div>Yüklənir…</div>'
 panel.firstChild.onclick=()=>panel.close()
 panel.onclose=()=>panel.remove()
 document.body.append(panel);panel.showModal()
 const content=panel.lastChild,title=panel.querySelector('h2')
 if(a==='allocation'){panel.dataset.tableRefresh=JSON.stringify([a,v]);
  title.textContent='Ödəniş bölgüsü · '+v
  try{
   const res=await call('query',{kind:'Əlaqələr',tx:v,size:20000})
   content.innerHTML=res.total?matrix('Əlaqələr',res,true):'Bölgü təqdim edilməyib'
  }catch(err){content.textContent=String(err)}
  return
 }
 const [k,id,pairs]=JSON.parse(v)
 title.textContent=k+' · '+(id||'Ətraflı')
 const groups=new Map()
 for(const [key,value] of pairs){
  const group=/IP|MAC|DNS|Şəbəkə|Gateway|Port|Mask/i.test(key)?'Şəbəkə':/Wiegand|Serial|Seriya|Firmware|Versiya/i.test(key)?'Avadanlıq':/İcazə|Faktiki|Yoxlama/i.test(key)?'İcazələr':'Məlumat'
  if(!groups.has(group))groups.set(group,[])
  groups.get(group).push('<div><dt>'+esc(key)+'</dt><dd>'+esc(value??'—')+'</dd></div>')
 }
 content.innerHTML=Array.from(groups,([g,items])=>'<h3>'+g+'</h3><dl class="facts">'+items.join('')+'</dl>').join('')
}
function pager(n){
 const pages=Math.max(1,Math.ceil(n/size)),financePage=financeUi.isFinancial(tab)||tab==="r"
 const move=(a,label,off)=>'<button type="button" data-a="'+a+'" data-v="'+n+'" '+(off?'disabled':'')+'>'+label+'</button>'
 return '<footer>'+n+' sətir '+move('prev','‹ Əvvəlki',!page)+(page+1)+' / '+pages+move('next','Növbəti ›',page+1>=pages)+'<select id="size" aria-label="Səhifədə sətir sayı">'+opts(financePage?[40,45,80,200]:[40,45,80,200,'Hamısı'],financePage?size:size>200?'Hamısı':size)+'</select></footer>'
}
function sideMenu(){
 const groups=[['','o'],['Sakinlər və əmlak','zu'],['RFID və infrastruktur',['rc','rf','infra']],['Maliyyə','tbpd'],['Hesabat və audit','rh'],['Sistem',['a','about']]]
 return groups.map(([title,items])=>{
  const links=Array.from(items).filter(visible).map(k=>btn('nav',labels[k],k,(k===tab||k==='a'&&['sec','db','quality','integrations','support'].includes(tab))?'active':'')).join('')
  return links&&((title?'<small>'+title+'</small>':'')+links)
 }).join('')
}
function displayCell(k,i,c){
 if(k==='h'&&i===1)return esc(azDate.timestampSeconds(c))
 if(k==='h'&&i===3)return esc(({init:'İlk hesabın yaradılması',initial:'İlkin kod baxışı',snapshot:'Arxiv sinxronizasiyası',login:'Giriş',logout:'Çıxış',loginFailed:'Uğursuz giriş',sessionResume:'Sessiyanın bərpası',sessionExpired:'Sessiya bitdi',sessionInvalid:'Sessiya etibarsızdır',sessionPolicy:'Sessiya müddəti',sessionRevoke:'Sessiya ləğvi',password:'Parol sıfırlandı',passwordChange:'Şifrə dəyişdi',account:'Hesab redaktəsi',profile:'Profil yeniləndi',accessDenied:'İcazə rədd edildi',unit:'Mənzil',pay:'Ödəniş',bill:'Faktura',backup:'Ehtiyat nüsxə',restore:'Bərpa',edit:'Düzəliş',user:'Yeni əməkdaş',rights:'İcazələr',reverse:'Ləğv',pdf:'PDF baxışı'})[c]||c)
 return esc(({p:[4],t:[4,5],d:[4],b:[3,4,5]}[k]||[]).includes(i)?azDate.display(c):c)
}



const securityEvents={login:'Uğurlu giriş',loginFailed:'Uğursuz giriş',sessionResume:'Sessiya bərpası',logout:'Çıxış',sessionExpired:'Sessiya bitdi',sessionInvalid:'Sessiya etibarsızdır',sessionPolicy:'Müddət dəyişikliyi',sessionRevoke:'Sessiya ləğvi',password:'Parol sıfırlama',passwordChange:'Şifrə dəyişikliyi',account:'Hesab redaktəsi',rights:'İcazə dəyişikliyi',user:'Yeni əməkdaş',inviteCreate:'Dəvət yaradıldı',inviteRevoke:'Dəvət ləğv edildi',registrationRequest:'Qeydiyyat müraciəti',registrationReject:'Müraciət rədd edildi',recoveryRequest:'Şifrə bərpası müraciəti',registration:'Hesab aktivləşdirildi',profile:'Profil yeniləndi',accessDenied:'İcazə rədd edildi'}
function securitySummaryCards(summary){
 return cards({'Aktiv hesablar':Number(summary.active),'Deaktiv hesablar':Number(summary.deactivated),'Bloklanmış hesablar':Number(summary.blocked),'24 saatda girişlər':Number(summary.login24h),'24 saatda uğursuz girişlər':Number(summary.failed24h),'Cari sessiya bitir':azDate.epoch(summary.expiresAt)})
}
async function securityPage(){
 const box=document.querySelector('#securityPage');if(!box)return
 try{
  if(securityPanel==='accounts'&&role==='admin'){
   const [summary,accounts]=await Promise.all([call('securitySummary'),call('staff')]);if(!box.isConnected)return;staff=accounts
   box.innerHTML=securitySummaryCards(summary)+'<div class="security-account-panel"><div class="security-heading"><div><h3>Hesablar və sessiyalar</h3><p>Aktiv status hesabın giriş hüququdur. Bu kompüterdə cari sessiya yalnız bir hesab üzərindədir.</p></div>'+btn('user','Əməkdaş əlavə et')+btn('addAdmin','Administrator əlavə et','','soft')+btn('inviteList','Qeydiyyat müraciətləri','','soft')+'</div>'+settingsCenter.staffCards(staff.map(r=>r.map((x,i)=>i===5||i===6?azDate.timestampSeconds(x):x)),name,btn,descriptions)+'</div>';
   settingsCenter.bindStaffFilter(box)
  }else{
   const q=await call('auditPage',{query:search,from:af,to:at,category:'security',event:securityEvent,offset:page*size,size});if(!box.isConnected)return;
   box.innerHTML='<div class="security-log-title"><h3>Giriş və sessiya hadisələri</h3><p>Qeydlər dəyişdirilə bilməz; vaxt Naxçıvan saatı ilə göstərilir.</p></div>'+table('h',q.rows)+pager(q.total);
   if(!printing)window.tableMenu?.restoreColumns(box,name)
  }
 }catch(err){box.textContent=String(err)}
}
async function auditPage(){
 let box=document.querySelector('#auditPage');if(!box)return
 try{let [q,summary]=await Promise.all([call('auditPage',{query:search,from:af,to:at,category:auditCategory,offset:page*size,size}),auditCategory==='security'&&role==='admin'?call('securitySummary'):Promise.resolve(null)]);if(!box.isConnected)return
 box.innerHTML=(summary?cards({'Aktiv hesablar':Number(summary.active),'Deaktiv hesablar':Number(summary.deactivated),'Bloklanmış hesablar':Number(summary.blocked),'24 saatda girişlər':Number(summary.login24h),'24 saatda uğursuz girişlər':Number(summary.failed24h),'Sessiya bitir':azDate.epoch(summary.expiresAt)}):'')+table('h',q.rows)+pager(q.total);if(!printing)window.tableMenu?.restoreColumns(box,name)}catch(err){box.textContent=String(err)}
}
let af='',at='',auditCategory='',securityPanel='accounts',securityEvent=''
let fillGeneration=0;
function queueArchiveFill(){clearTimeout(timer);fillGeneration++;const box=main.querySelector("#results");if(box){box.setAttribute("aria-busy","true");for(const button of box.querySelectorAll("footer button"))button.disabled=true}timer=setTimeout(fill,150)}
async function fill(){
 if(tab==='sec')return securityPage()
 if(tab==='h')return auditPage()
 let box=document.querySelector('#results');if(!box)return
 const k=kind,req=request(),generation=++fillGeneration
 try{
 const res=await call('query',req);if(!box.isConnected||generation!==fillGeneration)return
 box.innerHTML=(tab==='r'?'':cards(Object.fromEntries(Object.entries(res.sums).map(([key,x])=>[key,money(x)]))))+(res.total?matrix(k,res):'<article class="report-empty">'+(k==='Admin kartları'&&!search?'Bu mənbədə admin kartı yoxdur. Sakin kartları ayrıca göstərilir.':'Nəticə tapılmadı.')+'</article>')+pager(res.total);if(!printing)window.tableMenu?.restoreColumns(box,name)
 return {req,res}
 }catch(e){if(box.isConnected&&generation===fillGeneration)box.textContent=String(e)}finally{if(box.isConnected&&generation===fillGeneration)box.removeAttribute("aria-busy")}
}
function openRfidCapture(){
 const panel=document.createElement('dialog')
 panel.className='inspector'
 panel.innerHTML='<button type="button" class="dismiss" aria-label="Bağla">×</button><h2>Yerli RFID jurnalı</h2><p>TSV faylında hər sətirdə jurnal vaxtı, tab işarəsi və cihazın jurnal mətni olmalıdır.</p><label class="permit"><input type="checkbox"> Yeni UID-ləri yerli qəbul reyestrinə yaz</label><p>Qəbul reyestrindəki kartlara mənzil və giriş icazəsi təyin edilmir.</p><p role="status">Gözləyir</p><div class="actions"><button type="button">Faylı seç və başlat</button><button type="button" disabled>Dayandır</button><button type="button">Qəbul reyestri · Excel</button></div><p class="capture-export"></p>'
 const [close,start,stop,exportButton]=panel.querySelectorAll('button')
 const automatic=panel.querySelector('input')
 const exportStatus=panel.querySelector('.capture-export')
 const status=panel.querySelector('[role=status]')
 let active=false,timer
 function reset(){
  active=false
  clearTimeout(timer)
  start.disabled=false
  stop.disabled=true
  automatic.disabled=false
 }
 async function poll(){
  if(!active||!panel.open)return
  try{
   const result=await call('rfidCapturePoll')
   if(!active||!panel.open)return
   if(!result.running){reset();status.textContent='Dayandırılıb';return}
   status.textContent=result.last?'Son oxunuş · '+result.last+
    (result.autoRecord?(result.recorded?' · Reyestrə yazıldı':' · Artıq qeydə alınıb'):''):'Yeni kart oxunuşu gözlənilir'
   timer=setTimeout(poll,1000)
  }catch(err){reset();status.textContent=String(err)}
 }
 close.onclick=()=>panel.close()
 panel.onclose=()=>{reset();panel.remove();void call('rfidCaptureStop').catch(()=>{})}
 start.onclick=async()=>{
  start.disabled=true
  automatic.disabled=true
  try{
   await call('rfidCaptureStart',{autoRecord:automatic.checked})
   if(!panel.open)return
   active=true;stop.disabled=false
   await poll()
  }catch(err){reset();status.textContent=String(err)}
 }
 stop.onclick=async()=>{
  reset()
  try{await call('rfidCaptureStop');status.textContent='Dayandırılıb'}
  catch(err){status.textContent=String(err)}
 }
 exportButton.onclick=async()=>{
  exportButton.disabled=true
  try{exportStatus.textContent='Fayl saxlandı · '+await call('rfidCaptureExport')}
  catch(err){exportStatus.textContent=String(err)}
  finally{exportButton.disabled=false}
 }
 document.body.append(panel)
 panel.showModal()
}
function selectMonthRange(choice){
 const now=azDate.today(),source=azDate.parse(String(snap?.archiveLatestDay||''))
 const chosen=choice==='archive'&&source?source:now
 const range=reporting.monthBounds(chosen,choice==='previous'?-1:0,choice==='current')
 from=range.from;to=range.to;page=0
}
function monthFilters(archived){
 const modes=available('r').length?btn('ledger',local?'Portal tarixçəsinə bax':'Yerli uçota keç','','soft'):''
 const blocks='<select id="block" aria-label="Blok"><option value="">Bütün bloklar</option>'+opts([...new Set(data.u.map(x=>x[4]))],block)+'</select>'
 const views=archived?available('r').map(x=>btn('kindTab',x==='Mədaxil'?'Əməliyyatlar':x,x,x===kind?'':'soft')).join(''):''
 return '<div class="month-toolbar"><div class="month-toolbar-main"><div class="month-tabs">'+modes+views+'</div><div class="month-export">'+blocks+(archived?(can('export')||grants.some(k=>k.endsWith('.export'))?btn('xlsx','Excel'):''):(can('export')?btn('export','Excel • hesabat'):'')+(can('backup')?btn('backup','Arxivlə'):''))+'</div></div><div class="month-toolbar-filter"><div class="month-period">'+azDateField('from','Başlanğıc',from,'date',false,true)+azDateField('to','Son tarix',to,'date',false,true)+'</div><div class="month-presets">'+btn('monthRange','Bu ay','current','soft')+btn('monthRange','Keçən ay','previous','soft')+(archived?btn('monthRange','Arxiv ayı','archive','soft'):'')+'</div>'+ (archived?'<input id="search" placeholder="Mənzil ID, ev kodu və ya ad…" value="">'+(linked(kind)?btn('missing',onlyMissing?'Hamısını göstər':'Əlaqəsiz'):''):'')+btn('clearFilters','Sıfırla','', 'soft')+'</div></div>'
}
function snapshotUI(){
 if(!snap)return '</nav><article>Açılış balansı məlum deyil. '+(role==='admin'?btn('openpack','Məlumat paketini aç'):'')+'</article>'
 let names=available(tab);if(!names.length)return '</nav><p>Baxış icazəsi yoxdur</p>'
 if(!names.includes(kind))kind=names[0]
 clearTimeout(timer);if(tab!=='r')timer=setTimeout(fill,100)
 if(tab==='r')return monthFilters(true)+'</nav><div id="monthArchiveSummary" class="report-center" aria-live="polite"></div>'+(kind==='Hesabat'?'<p>Arxiv hesabatı mənbə sənədini bütöv göstərir; yuxarıdakı dövr xülasəsi ayrıca hesablanır.</p>':'')+'<div id="results">Yüklənir…</div>'
 return names.map(x=>btn('kindTab',x==='Mədaxil'?'Əməliyyatlar':x==='Mənzillər'?'Mənzillər · arxiv':x,x,x===kind?'':'soft')).join('')+'<input id="search" placeholder="'+(tab==='infra'?'Ad, IP, model, blok…':tab==='rf'?'Kart UID, mənzil, blok…':linked(kind)?'Mənzil ID, ev kodu və ya ad…':'Axtar…')+'" value="">'+(tab==='r'?'<div class="dates">'+azDateField('from','Başlanğıc',from,'date',false,true)+azDateField('to','Son tarix',to,'date',false,true)+'</div>':'')+(linked(kind)?btn('missing',onlyMissing?'Hamısını göstər':'Əlaqəsiz'):'')+btn('clearFilters','Sıfırla')+(can('export')||grants.some(k=>k.endsWith('.export'))?btn('xlsx','Excel'):'')+'</nav><p>Portal və Excel • yalnız baxış • '+esc(azDate.timestamp(snap.time))+' • Yerli uçota daxil edilməyib</p>'+(tab==='rf'?mirrorUI():'')+(tab==='r'?'<div id="monthArchiveSummary" class="report-center"></div>':'')+'<div id="results">Yüklənir…</div>'
}
async function related(id,archiveOnly=false){
 let rows=''
 const kinds=['Hesab girişləri','Mədaxil','Fakturalar','RFID kartları']
 if(archiveOnly)kinds.unshift('Əmlaklar','Mənzillər')
 for(let k of kinds){
 if(!snap?.counts[k])continue
 let r=await call('query',{kind:k,unit:id,size:20000})
 if(r.total)rows+='<details '+(k==='Hesab girişləri'?'open':'')+'><summary>'+k+' • '+r.total+'</summary>'+matrix(k,r,true)+'</details>'
 }
 return rows
}
function saved(path){dlg.innerHTML='<h2>Fayl saxlandı</h2><p>'+esc(path)+'</p>'+btn('folder','Qovluğu aç',path);dlg.showModal()}
const main=document.querySelector('main'),esc=x=>String(x??'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;'),money=x=>financeUi.amount(x/100)+' ₼',sum=(r,i)=>r.reduce((a,b)=>a+b[i],0),today=azDate.today(),mo=today.slice(0,7)
let printing=false,archiveSummaryPending=null;
let demo=false,role='',name='',data={},tab='o',block='',search='',page=0,size=40,from=mo+'-01',to=today,focus='',sheet,filter=''
const call=(op,v={})=>window.__TAURI__.core.invoke('api',{a:{op,demo,registry,...v}})
// Only genuine user activity renews the session; background polls never do.
let lastSessionTouch=0,sessionTouchPending=false
function renewOnActivity(event){
 if(!role||!event.isTrusted||document.visibilityState!=='visible'||sessionTouchPending||Date.now()-lastSessionTouch<1000)return
 lastSessionTouch=Date.now();sessionTouchPending=true
 void call('sessionTouch').catch(()=>{}).finally(()=>{sessionTouchPending=false})
}
for(const event of ['pointerdown','keydown','wheel'])document.addEventListener(event,renewOnActivity,{capture:true,passive:true})
const labels={quality:'Məlumat keyfiyyəti',integrations:'RFID və inteqrasiya',support:'Sistem və dəstək',db:'Baza və ehtiyat nüsxə',rc:'Kart qeydiyyatı',z:'Sakinlər və hesablar',rf:'RFID kartları',infra:'İnfrastruktur',o:'İcmal',u:'Yerli mənzillər',t:'Xidmətlər',b:'Fakturalar',p:'Ödənişlər',d:'Borclar',r:'Ay sonu',h:'Audit',sec:'Təhlükəsizlik',a:'Ayarlar',about:'Proqram haqqında'}
const cols={u:'ID|Kod|Kompleks / MTK|Bina|Blok|Mərtəbə|№|Növ|Sahə m²|Vəziyyət|Mülkiyyətçi|Sakin|Əlaqə|İstifadəçi',b:'№|Mənzil ID|Xidmət|Dövr|Verilib|Son tarix|Məbləğ|Ödənib|Qalıq|Status',p:'ID|Ödəyici|Mənzil ID|Məbləğ|Tarix|Status|Əməliyyat|Üsul|Operator|İstinad|Qeyd|Ləğv səbəbi',t:'ID|Mənzil ID|Xidmət|Tarif|Başlanğıc|Son',d:'Mənzil ID|Kod|Blok|Sakin|İlk son tarix|Açıq faktura|Hesablanıb|Ödənib|Borc',h:'ID|Vaxt · Naxçıvan|İstifadəçi|Əməliyyat|Məlumat',x:'Ödəniş|Faktura|Məbləğ'}
const az={active:'Vəziyyət',display:'Əməkdaşın adı',old:'Cari şifrə',code:'Yalnız ilkin kod',unit:'Mənzil ID',payer:'Ödəyici',amount:'Məbləğ (₼)',day:'Tarix',ref:'Unikal qəbz / istinad',note:'Qeyd',method:'Üsul',name:'İstifadəçi adı',pw:'Şifrə (10+ simvol)',title:'Xidmət adı',start:'İlk ay',finish:'Son ay',period:'Hesab ayı',issued:'Verilmə tarixi',due:'Son ödəmə tarixi',id:'Faktura № (boş — avtomatik)',reason:'Ləğv səbəbi',role:'Səlahiyyət',path:'Arxiv faylının tam yolu'}
const pendingDates=new Map()
function hydrateDateFields(root){for(const box of root.querySelectorAll('[data-az-date]')){const hidden=box.querySelector('input[type=hidden]'),input=box.querySelector('input[type=text]'),value=pendingDates.get(hidden.id||hidden.name)||'';hidden.value=value;input.value=azDate.display(value)}}
function azDateField(key,label,value,type='date',required=false,filter=false){
 pendingDates.set(key,azDate.parse(value,type==='month'))
 const placeholder=type==='month'?'AA.İİİİ':'GG.AA.İİİİ'
 return '<div class="az-date" data-az-date="'+type+'"><label>'+esc(label)+(required?' *':'')+
  '<span><input type="text" inputmode="numeric" autocomplete="off" placeholder="'+placeholder+'" value="" '+(required?'required':'')+'>'+
  '<button type="button" data-open-calendar aria-label="'+esc(label)+' · '+(type==='month'?'Ay seç':'Tarix seç')+'">▦</button></span></label>'+
  '<input type="hidden" '+(filter?'id':'name')+'="'+esc(key)+'" value=""></div>'
}
const btn=(a,t,v='',c='')=>'<button type="button" class="'+c+'" data-a="'+a+'" data-v="'+esc(v)+'">'+esc(t)+'</button>',opts=(list,v)=>list.map(x=>'<option '+(x==v?'selected':'')+'>'+esc(x)+'</option>').join(''),field=(k,t='text',v='',required=true)=>t==='date'||t==='month'?azDateField(k,az[k]||k,v,t,required):'<label>'+esc(k==='ID'?'Mənzil ID':k==='Kod'?'Evin kodu':az[k]||k)+(required&&!Array.isArray(t)?' *':'')+(Array.isArray(t)?'<select name="'+k+'">'+opts(t,v)+'</select>':'<input autocomplete="off" '+(k==='unit'?'list="units"':'')+' name="'+k+'" type="'+t+'" value="'+esc(v)+'" '+(required?'required':'')+'>')+'</label>'
const dlg=document.createElement('dialog');document.body.append(dlg)
function form(op,title,fields,ok='Yadda saxla'){delete dlg.dataset.tableRefresh;dlg.scrollTop=0;dlg.innerHTML='<h2>'+title+'</h2><form data-op="'+op+'">'+fields+'<footer><button>'+ok+'</button></footer></form>';hydrateDateFields(dlg);dlg.showModal()}
function notify(e){let el=document.createElement('div');el.className='toast';el.textContent=e;document.body.append(el);el.onclick=()=>el.remove();setTimeout(()=>el.remove(),8000)}
let authFirst=false,authMode='login';
function paintAuth(){
 main.dataset.page='auth';main.removeAttribute('data-table-workspace');main.removeAttribute('data-printing');
 main.innerHTML=authUi.render(authFirst,authMode,isolated);
 const form=main.querySelector('form'),saved=localStorage.getItem('rahat.rememberName');authUi.bindCode(form);
 if(!authFirst&&authMode==='login'&&saved){form.elements.name.value=saved;form.elements.rememberName.checked=true}
}
async function login(){
 isolated=await call('isolated');authFirst=await call('status');authMode='login'
 if(!authFirst){const saved=await call('resume');if(saved){name=saved.name;role=saved.role;grants=await call('me');applyTablePreferences();tab=visible('o')?'o':visible('u')?'u':'z';local=false;await refresh();return}}
 paintAuth()
}
function inviteResult(value){
 dlg.replaceChildren()
 const heading=document.createElement('h2');heading.textContent='Dəvət kodu yaradıldı'
 const message=document.createElement('p');message.textContent='İstifadəçi: '+String(value.name)+' · Son istifadə: '+azDate.epoch(value.expires)+'. Kodu əməkdaşa təhlükəsiz şəkildə verin. Kod yalnız bir dəfə göstərilir.'
 const code=document.createElement('code');code.className='invite-secret';code.textContent=String(value.code)
 const actions=document.createElement('div');actions.className='actions'
 const copy=document.createElement('button');copy.type='button';copy.textContent='Kodu kopyala';copy.onclick=async()=>{try{await navigator.clipboard.writeText(code.textContent);notify('Dəvət kodu kopyalandı')}catch(_){notify('Kodu seçib əl ilə kopyalayın')}}
 const close=document.createElement('button');close.type='button';close.textContent='Bağla';close.onclick=()=>dlg.close();actions.append(copy,close);dlg.append(heading,message,code,actions)
 if(!dlg.open)dlg.showModal()
}
async function inviteList(){
 const [list,requests,recoveries]=await Promise.all([call('inviteList'),call('registrationRequests'),call('recoveryList')]);dlg.replaceChildren()
 const h=document.createElement('h2');h.textContent='Qeydiyyat müraciətləri və aktivləşdirmə'
 const note=document.createElement('p');note.textContent='Müraciəti yoxlayın, rol və icazələri təyin edin. Təsdiqdən sonra kod yalnız bir dəfə göstərilir.'
 const requestGrid=document.createElement('div');requestGrid.className='invite-list'
 const requestStatus={pending:'Təsdiq gözləyir',approved:'Aktivləşdirmə gözləyir',rejected:'Rədd edilib',activated:'Aktivləşdirilib'}
 for(const [username,first,last,father,created,state,hasPassword] of requests){
  const card=document.createElement('article'),title=document.createElement('h3'),desc=document.createElement('p'),badge=document.createElement('span')
  title.textContent=[first,last,father].filter(Boolean).join(' ');desc.textContent=String(username)+' · '+azDate.epoch(created);badge.textContent=requestStatus[state]||'Naməlum';const details=document.createElement('div'),heading=document.createElement('div'),controls=document.createElement('div');card.className='recovery-card';details.className='recovery-details';heading.className='recovery-heading';controls.className='recovery-actions';heading.append(title,badge);details.append(heading,desc);card.append(details,controls)
  if(Number(hasPassword)===1&&(state==='pending'||state==='approved')){const approve=document.createElement('button');approve.type='button';approve.textContent=state==='pending'?'Təsdiqlə və kod yarat':'Yeni kod yarat';approve.dataset.a='inviteCreate';approve.dataset.v=String(username);controls.append(approve)}
  if(state==='pending'){const reject=document.createElement('button');reject.type='button';reject.className='soft';reject.textContent='Rədd et';reject.dataset.a='registrationReject';reject.dataset.v=String(username);controls.append(reject)}
  requestGrid.append(card)
 }
 if(!requests.length){const empty=document.createElement('p');empty.textContent='Hələ müraciət yoxdur.';requestGrid.append(empty)}
 const actions=document.createElement('h3');actions.textContent='Aktivləşdirmə kodlarının tarixçəsi'
 const grid=document.createElement('div');grid.className='invite-list'
 for(const [username,accountRole,issuer,created,expires,status] of list){
  const card=document.createElement('article'),title=document.createElement('h3'),desc=document.createElement('p'),state=document.createElement('span')
  title.textContent=String(username);desc.textContent=settingsCenter.roleLabel(accountRole)+' · '+String(issuer)+' · '+azDate.epoch(created)+' / '+azDate.epoch(expires);state.textContent=String(status);const details=document.createElement('div'),heading=document.createElement('div'),controls=document.createElement('div');card.className='recovery-card';details.className='recovery-details';heading.className='recovery-heading';controls.className='recovery-actions';heading.append(title,state);details.append(heading,desc);card.append(details,controls)
  if(status==='Aktiv'){const revoke=document.createElement('button');revoke.type='button';revoke.className='soft';revoke.textContent='Dəvəti ləğv et';revoke.dataset.a='inviteRevoke';revoke.dataset.v=String(username);controls.append(revoke)}
  grid.append(card)
 }
 if(!list.length){const empty=document.createElement('p');empty.textContent='Hələ dəvət yaradılmayıb.';grid.append(empty)}
 const recoveryHeading=document.createElement('h3');recoveryHeading.textContent='Şifrə bərpası müraciətləri'
 const recoveryGrid=document.createElement('div');recoveryGrid.className='invite-list'
 for(const [username,created,first,last,accountRole,active,lastLogin,jobTitle] of recoveries){
  const card=document.createElement('article'),label=document.createElement('h3'),desc=document.createElement('p'),date=document.createElement('p'),badge=document.createElement('span'),reset=document.createElement('button')
  label.textContent=[first,last].filter(Boolean).join(' ')||String(username)
  desc.textContent='İstifadəçi: '+String(username)+' · '+settingsCenter.roleLabel(accountRole)+(jobTitle?' · '+String(jobTitle):'')
  date.textContent='Müraciət: '+azDate.epoch(created)+' · Son giriş: '+(lastLogin?azDate.timestamp(lastLogin):'Məlumat yoxdur')
  badge.textContent='Təsdiq gözləyir · '+settingsCenter.statusLabel(Number(active))
  reset.type='button';reset.textContent='Şifrəni sıfırla';reset.dataset.a='recoverAccount';reset.dataset.v=String(username);card.className='recovery-card';const details=document.createElement('div'),heading=document.createElement('div'),actions=document.createElement('div');details.className='recovery-details';heading.className='recovery-heading';actions.className='recovery-actions';heading.append(label,badge);details.append(heading,desc,date);actions.append(reset);card.append(details,actions);recoveryGrid.append(card)
 }
 if(!recoveries.length){const p=document.createElement('p');p.textContent='Gözləyən bərpa müraciəti yoxdur.';recoveryGrid.append(p)}
 dlg.append(h,note,requestGrid,recoveryHeading,recoveryGrid,actions,grid);if(!dlg.open)dlg.showModal()
}
function table(k,list,limit=false){
 let r=limit?list.slice(page*size,(page+1)*size):list
 return '<div class="scroll" tabindex="0"><table data-table-key="local:'+esc(k)+'" class="'+(['u','d'].includes(k)?'linked':'')+'"><thead><tr>'+cols[k].split('|').map(h=>'<th>'+(k==='u'&&h==='ID'?'Mənzil ID':h==='Kod'?'Evin kodu':h)+'</th>').join('')+'</tr></thead><tbody>'+r.map(row=>'<tr data-row-key="'+esc(row[0])+'">'+row.map((c,i)=>'<td data-search="'+esc(c??'')+'">'+(i===0&&('upd'.includes(k)||k==='t'&&can('invoice'))&&!(dlg.open&&k==='u')?btn(k,c,row[0],'link'):({b:[6,7,8],p:[3],d:[6,7,8],x:[2],t:[3]}[k]||[]).includes(i)?'<span class="amount">'+money(c)+'</span>':displayCell(k,i,c))+'</td>').join('')+'</tr>').join('')+'</tbody></table>'+(r.length?'':'<p>Məlumat yoxdur</p>')+'</div>'+(limit?pager(list.length):'')
}
const cards=o=>'<div class="cards">'+Object.entries(o).map(([t,v])=>'<article class="'+financeUi.cardClass(t,v)+'">'+esc(t)+'<strong>'+esc(v)+'</strong></article>').join('')+'</div>'
async function loadOperationsCenter(){
 const box=document.getElementById('operationsCenter');if(!box)return;const pageTab=tab
 try{
  if(pageTab==='quality'){const v=await call('qualityStatus');if(box.isConnected)operationsCenter.quality(box,v)}
  else if(pageTab==='integrations'){const v=await call('integrationStatus');if(box.isConnected)operationsCenter.integration(box,v,lastConflict)}
  else if(pageTab==='support'){const v=role==='admin'?await call('systemDiagnostics'):null;if(box.isConnected)operationsCenter.system(box,v,role==='admin')}
 }catch(e){box.textContent=String(e)}
}
let backupBusy=false,backupNext=0
async function checkBackupAuto(){
 if(!role||backupBusy||Date.now()<backupNext)return;backupNext=Date.now()+600000;backupBusy=true
 try{if(await call('backupAuto')){if(tab==='db'&&!dlg.open)await loadBackupCenter()}}catch(e){if(role==='admin'&&!String(e).includes('SESSION_EXPIRED'))notify('Avtomatik ehtiyat nüsxə alınmadı: '+String(e))}finally{backupBusy=false}
}
setInterval(()=>{void checkBackupAuto()},600000)
async function loadBackupCenter(){
 const box=document.getElementById('backupCenter');if(!box)return
 try{const result=await call('backupList');if(!box.isConnected)return;backupCenter.mount(box,{data:result,admin:role==='admin',api:call,reload:loadBackupCenter,restore:f=>{
  form('restore','Məlumatları arxivlə əvəz et','<p>Əvvəl cari baza arxivlənəcək. Hesablar və audit qorunacaq.</p><p data-backup-selected></p><input type="hidden" name="path">','Bərpa et')
  dlg.querySelector('[data-backup-selected]').textContent=f.name;dlg.querySelector('[name="path"]').value=f.path
 }})}catch(e){box.textContent=String(e)}
}
async function refresh(){data=await call('list');if(!myProfile&&role)myProfile=await call('profileInfo');if(snap===null)snap=await call('snapshot');render();tick();void checkBackupAuto()}
function profileData(v,r,b){
 const p=data.p.filter(x=>x[2]===v),t=data.t.filter(x=>x[1]===v)
 return '<details><summary>Mənzil və əlaqə məlumatları</summary><dl class="fields">'+keys.map((k,i)=>'<dt>'+esc(k)+'</dt><dd>'+esc(r[i]||'—')+'</dd>').join('')+'</dl></details>'+
 (b.length||p.length||t.length?'<details><summary>Yerli uçot • '+b.length+' faktura, '+p.length+' ödəniş</summary>'+(t.length?table('t',t):'')+(b.length?table('b',b):'')+(p.length?table('p',p):'')+'</details>':'<p>Yeni yerli əməliyyat yoxdur.</p>')
}
let aboutMeta=null,aboutError='',aboutLoading=false
async function loadAbout(){
 if(aboutLoading)return;aboutLoading=true;aboutError='';
 try{aboutMeta=await window.__TAURI__.core.invoke('product_metadata')}catch(e){aboutError='Məhsul məlumatları oxuna bilmədi. Yenidən yoxlayın.'}
 finally{aboutLoading=false;const view=document.getElementById('productAbout');if(view)productAbout.mount(view,aboutMeta&&{...aboutMeta,session_user:myProfile?.display||name,session_login:myProfile?.lastLogin?azDate.timestamp(myProfile.lastLogin):'Məlumat yoxdur'},aboutError)}
}
function render(){
 if(!role)return;
 main.dataset.page=tab;main.toggleAttribute('data-printing',printing);main.toggleAttribute('data-table-workspace',financeUi.isTableWorkspace(tab))
 if(!printing&&(financeUi.isFinancial(tab)||tab==="r")&&size>200){size=200;page=0}
 let admin=role==='admin',units=data.u.filter(r=>!block||r[4]===block),ids=new Set(units.map(r=>r[0])),bs=data.b.filter(r=>!block||ids.has(r[1])),ps=data.p.filter(r=>!block||ids.has(r[2])),ts=data.t.filter(r=>!block||ids.has(r[1])),inRange=d=>d>=from&&d<=to,p=ps.filter(r=>inRange(r[4])&&r[5]==='Aktiv'),b=bs.filter(r=>inRange(r[4]))
 let html='<aside>'+brand+'<small>GƏNCLƏR ŞƏHƏRİ</small>'+sideMenu()+'<small>●  Oflayn · yerli baza</small></aside><section><header><b>'+(isolated?'SINAQ • ':available(tab).length&&!local?'':'Yerli • ')+labels[tab]+'</b>'+btn('profile','','','soft')+(tab!=='about'&&can('export')?btn('print','PDF / Çap'):'')+'</header><h2 class="print">Gənclər şəhəri • '+labels[tab]+' '+'<span data-print-block></span>'+'</h2><nav>'
 if(!['a','about','h','sec','db','quality','integrations','support','z','infra','rf','r'].includes(tab)&&tab!=='o'&&!(tab==='t'&&available('t').length&&!local))html+='<select id="block"><option value="">Bütün bloklar</option>'+opts([...new Set(data.u.map(x=>x[4]))],block)+'</select>'
 let archive=available(tab).length&&(!local||['z','infra','rf'].includes(tab))
 if(['a','sec','db','quality','integrations','support'].includes(tab))html+='<div class="settings-subnav" role="navigation" aria-label="Ayarlar kateqoriyaları">'+['a','sec','db','quality','integrations','support'].filter(visible).map(k=>btn('nav',k==='a'?'Ümumi ayarlar':labels[k],k,k===tab?'active':'soft')).join('')+'</div>';
 if(tab==='rf'&&admin)html+=btn('rfidCaptureOpen','Yerli jurnal oxunuşu')+(snap?btn('source','V5 Excel reyestrini seç'):'')
 if(available(tab).length&&['b','p','d','t'].includes(tab))html+=btn('ledger',local?'Portal tarixçəsinə bax':'Yerli uçota keç')
 if(tab==='rc'&&admin){html+='</nav><div id="rfidRegistration"></div>'}else if(['quality','integrations','support'].includes(tab)){
 html+='</nav><div id="operationsCenter" aria-live="polite">Yüklənir…</div>';queueMicrotask(loadOperationsCenter)
 }else if(tab==='db'){
 html+='</nav><div id="backupCenter" aria-live="polite">Yüklənir…</div>';queueMicrotask(loadBackupCenter)
 }else if(tab==='sec'){
 if(role!=='admin')securityPanel='history'
 html+='<div class="security-nav">'+(role==='admin'?btn('securityPanel','Hesablar və sessiyalar','accounts',securityPanel==='accounts'?'active':'soft'):'')+btn('securityPanel','Giriş və sessiya tarixçəsi','history',securityPanel==='history'?'active':'soft')+btn('nav','Ümumi audit','h','soft')+btn('securityReload','Yenilə','','soft')+'</div></nav>'
 if(securityPanel==='history'){html+='<div class="security-filters"><label>Axtar<input id="search" placeholder="İstifadəçi, qeyd və əməliyyat" value=""></label><label>Hadisə<select id="securityEvent"><option value="">Bütün hadisələr</option>'+Object.entries(securityEvents).map(([k,t])=>'<option value="'+k+'" '+(securityEvent===k?'selected':'')+'>'+t+'</option>').join('')+'</select></label>'+azDateField('af','Başlanğıc',af,'date',false,true)+azDateField('at','Son tarix',at,'date',false,true)+'<div class="security-range">'+btn('securityRange','Bu gün','today','soft')+btn('securityRange','7 gün','week','soft')+btn('securityRange','30 gün','month','soft')+btn('securityRange','Hamısı','all','soft')+'</div></div>'}
 html+='<div id="securityPage" data-security-panel="'+(securityPanel==='accounts'?'accounts':'history')+'">Yüklənir…</div>';clearTimeout(timer);timer=setTimeout(fill,100)
 }else if(tab==='h'){
 html+='<input id="search" placeholder="İşçi, əməliyyat və ya qeyd" value=""><label>Audit kateqoriyası<select id="auditCategory"><option value="">Bütün hadisələr</option><option value="security" '+(auditCategory==='security'?'selected':'')+'>Təhlükəsizlik və giriş</option><option value="work" '+(auditCategory==='work'?'selected':'')+'>Uçot əməliyyatları</option></select></label>'+azDateField('af','Başlanğıc',af,'date',false,true)+azDateField('at','Son tarix',at,'date',false,true)+btn('clearFilters','Sıfırla')+'</nav><div id="auditPage">Yüklənir…</div>';clearTimeout(timer);timer=setTimeout(fill,100)
 }else if(tab==='o'){
 html+='</nav><div id="reportCenter" class="report-center"></div>'
 }else if(archive||tab==='z'||tab==='rf'&&admin){html+=snapshotUI()}else if(tab==='r'){
 html+=monthFilters(false)+'</nav><div id="reportCenter" class="report-center"></div><h3 class="month-table-heading">Aktiv əməliyyatlar · '+p.length+'</h3>'+table('p',p,true)
 }else if(tab==='about'){
 html+='</nav><div id="productAbout"></div>';
 }else if(tab==='a'){
 const appearance=can('settings')?'<label>Rəng mövzusu<select id="theme" aria-label="Görünüş">'+opts(['Açıq','Tünd','Matrix','Mavi'],({'':'Açıq',dark:'Tünd',matrix:'Matrix',blue:'Mavi'})[localStorage.theme||''])+'</select></label><label>Şrift ölçüsü<select id="fontScale">'+opts(['90%','100%','110%','120%','130%'],document.documentElement.dataset.scale+'%')+'</select></label>'+'<div class="settings-field"><span>Şüşə effekti</span>'+btn('glass',localStorage.glass==='1'?'Aktiv':'Bağlı','','soft')+'</div>'+settingsCenter.preferenceFields(tablePreferences)+'<div class="settings-reset">'+btn('resetTablePrefs','Cədvəl ayarlarını sıfırla','','soft')+'</div>':''
 html+='</nav>'+settingsCenter.render({admin,btn,appearance,backup:can('backup')?btn('nav','Baza və ehtiyat nüsxə','db'):'',
 transfer:admin?btn('seal','Paket yarat')+(!snap&&!data.u.length?btn('openpack','Paketi bərpa et'):''):'',
 quality:admin,rfid:(snap&&admin?btn('source','Excel faylını seç'):'')+mirrorUI(),audit:admin})
 }else{
 const normalizedSearch=search.toLocaleLowerCase('az')
 let r={b:bs,p:ps,t:ts,u:units,h:data.h,d:tab==='d'?financeUi.debtRows(units,bs):[]}[tab].filter(x=>(!normalizedSearch||x.join(' ').toLocaleLowerCase('az').includes(normalizedSearch))&&(!filter||x.includes(filter)))
 html+='<input id="search" placeholder="'+(tab==='u'?'Mənzil ID, kod, sakin…':'Axtar · '+labels[tab])+'" value="">'+('bp'.includes(tab)?'<select id="filter"><option value="">Hamısı</option>'+opts(tab==='b'?['Açıq','Qismən','Ödənilib']:['Aktiv','Ləğv','Bank','Nağd','Terminal'],filter)+'</select>':'')+btn('clearFilters','Sıfırla')+((tab==='u'?can('units.create')&&can('accounts'):can('invoice')||can(tab==='b'?'bills.create':'rates.create'))?({u:btn('unit','+ Mənzil'),b:btn('bill','Aylıq fakturalar'),t:btn('service','+ Tarif')}[tab]||''):'')+(tab==='p'&&can('pay')?btn('pay','+ Ödəniş'):'')+'</nav>'+(tab==='d'?cards({'Mənzil':r.length,'Açıq faktura':sum(r,5),'Borc':money(sum(r,8))}):'')+table(tab,r,true)
 }
 if(snap&&!archive&&'btprd'.includes(tab))html=html.replace('</header>','</header><p>Yerli uçot • Portal tarixçəsi və ilkin borc buraya daxil deyil.</p>');main.innerHTML=html+'</section>';const unitOptions=document.createElement('datalist');unitOptions.id='units';for(const r of data.u||[]){const option=document.createElement('option');option.value=String(r[0]??'');option.textContent=String(r[1]??'')+' '+String(r[11]??'');unitOptions.append(option)}main.append(unitOptions);hydrateDateFields(main);if(!printing)window.tableMenu?.restoreColumns(main,name)
const reportCenter=main.querySelector('#reportCenter');if(reportCenter){if(tab==='o')reporting.overview(reportCenter,{data,snap,can,visible});else if(tab==='r')reporting.month(reportCenter,{bills:bs,payments:ps,from,to,block})};const archiveSummary=main.querySelector('#monthArchiveSummary');archiveSummaryPending=archiveSummary?reporting.archiveMonth(archiveSummary,{call,from,to,block,snap,pageResult:fill()}):null;const reportFrom=main.querySelector('[data-report-from]'),reportTo=main.querySelector('[data-report-to]');if(reportFrom)reportFrom.textContent=azDate.display(from);if(reportTo)reportTo.textContent=azDate.display(to);const printBlock=main.querySelector('[data-print-block]');if(printBlock)printBlock.textContent=block;const reportBlock=main.querySelector('[data-report-block]');if(reportBlock)reportBlock.textContent=block||'Bütün bloklar';if(tab==='a')settingsCenter.hydrateIdentity(main,myProfile,name,role);if(tab==='about'){const view=main.querySelector('#productAbout');if(view)productAbout.mount(view,aboutMeta&&{...aboutMeta,session_user:myProfile?.display||name,session_login:myProfile?.lastLogin?azDate.timestamp(myProfile.lastLogin):'Məlumat yoxdur'},aboutError);if(!aboutMeta&&!aboutError)void loadAbout()};const searchInput=main.querySelector('#search');if(searchInput)searchInput.value=search;const profileButton=main.querySelector('button[data-a="profile"]');if(profileButton){profileButton.textContent=settingsCenter.fullName(myProfile)||name;if(settingsCenter.validAvatar(myProfile?.avatar)){const pic=document.createElement('img');pic.className='header-avatar';pic.alt='';pic.src=myProfile.avatar;profileButton.prepend(pic)}}if(tab==='rc'&&admin)rfidRegistration.mount(main.querySelector('#rfidRegistration'),{call,notify,onSource:async()=>{await call('source');snap=null;await refresh()}})
}

const keys=cols.u.split('|')
function mapping(){
 let defaults=['id','kod','kompleks','bina','blok','mərtəbə','nömrə','növ','sahə','vəziyyət','mülkiyyətçi','sakin','əlaqə','istifadəçi']
 form('map','Sütunları uyğunlaşdırın',keys.map((k,i)=>'<label>'+k+'<select name="'+i+'"><option value="">—</option>'+sheet[0].map((c,j)=>'<option value="'+j+'" '+([k,defaults[i]].some(x=>x.toLocaleLowerCase('az')===c.toLocaleLowerCase('az'))?'selected':'')+'>'+esc(c)+'</option>').join('')+'</select></label>').join(''),'Ön baxış')
}
dlg.oncancel=e=>{if(back){e.preventDefault();dlg.querySelector('.dismiss')?.click()}};dlg.onclose=()=>{if(!dlg.open){delete dlg.dataset.tableRefresh;dlg.replaceChildren()}}
document.onclick=async e=>{
 const el=e.target.closest('button[data-a]');if(!el)return
 let {a,v}=el.dataset
 try{
 if(a==='authMode'&&!role&&!authFirst){authMode=['register','activate'].includes(v)?v:'login';paintAuth();return}
 if(a==='authTogglePassword'&&!role){const input=main.querySelector('input[name="'+(v==='confirmPw'?'confirmPw':'pw')+'"]');if(input){const show=input.type==='password';input.type=show?'text':'password';el.title=show?'Şifrəni gizlət':'Şifrəni göstər';el.setAttribute('aria-pressed',String(show));el.setAttribute('aria-label',show?'Şifrəni gizlət':'Şifrəni göstər')}return}
 if(a==='authHelp'&&!role){authMode='help';paintAuth();return}
 if(a==='inviteList'&&role==='admin'){await inviteList();return}
 if(a==='inviteCreate'&&role==='admin'){if(!v)return;if(dlg.open)dlg.close();form('inviteCreate','Müraciəti təsdiqlə',settingsCenter.inviteFields(field,descriptions),'Təsdiqlə və 15 dəqiqəlik kod yarat');const f=dlg.querySelector('form');f.elements.name.value=v;f.elements.name.readOnly=true;settingsCenter.bindPermissions(f);return}
 if(a==='recoverAccount'&&role==='admin'){if(!v)return;if(dlg.open)dlg.close();form('password','Şifrəni sıfırla','<p>Əməkdaşı tanıdığınıza əmin olun. Yeni şifrəni təhlükəsiz şəkildə verin.</p><input type=hidden name=name>'+field('pw','password'),'Şifrəni sıfırla');dlg.querySelector('input[name=name]').value=v;return}
 if(a==='registrationReject'&&role==='admin'){if(confirm('Qeydiyyat müraciəti rədd edilsin?')){await call('registrationReject',{name:v});await inviteList()}return}
 if(a==='inviteRevoke'&&role==='admin'){if(confirm('Bu dəvəti ləğv etmək istəyirsiniz?')){await call('inviteRevoke',{name:v});await inviteList()}return}
 if(a==='productLink'){await window.__TAURI__.core.invoke('open_product_link',{key:v});return}
 if(a==='aboutReload'){aboutMeta=null;await loadAbout();return}
 if(a==='rfidCaptureOpen'&&role==='admin'){openRfidCapture();return}
 if(a==='rowinfo'||a==='allocation')return detailsPanel(a,v)
 if(a==='clearFilters'){search=filter=block=af=at=auditCategory='';onlyMissing=false;page=0;if(tab==='r')selectMonthRange(!local&&available('r').length?'archive':'current');else{from=mo+'-01';to=today}render();return}
 if(a==='monthRange'&&tab==='r'){if(!['archive','current','previous'].includes(v))return;selectMonthRange(v);render();return}
 if(a==='close'){if(back){let id=back;back='';a='u';v=id}else dlg.close()}
 if(a==='ledger'||a==='kindTab'){filter='';if(a==='ledger'){local=!local;if(tab==='r')selectMonthRange(local?'current':'archive')}else kind=available(tab).find(x=>x===v)||available(tab)[0]||'';page=0;onlyMissing=false;search=block='';render()}
 if(a==='opsReload'){await loadOperationsCenter();return}
 if(a==='folder')await call('folder',{path:v})
 if(a==='xlsx'){el.disabled=true;el.textContent='Yazılır…';try{saved(await call('archiveExport',{...request(),headers:headers(kind)}))}finally{el.disabled=false;el.textContent='Excel'}}
 if(a==='initial'){let [index,unit]=JSON.parse(v);if(el.dataset.open){el.textContent='İlkin kod';delete el.dataset.open;return}
 try{el.textContent=(await call('initial',{index,unit}))+' • Gizlət';el.dataset.open='1';setTimeout(()=>{delete el.dataset.open;el.textContent='İlkin kod'},15000)}catch(err){el.textContent='Təsdiqlənməyib • PDF-ə baxın'}}
 if(a==='sessionPolicy'){let [n,,,,,,,,,,hours]=staff[+v];form('sessionPolicy','Sessiya müddəti • '+esc(n),'<input type=hidden name=name value="'+esc(n)+'">'+settingsCenter.sessionHours(hours)+'<p>Son real fəaliyyətdən sonra seçilən müddət hesablanır. Dəyişiklik növbəti girişdən qüvvəyə minir; cari sessiya ləğv ediləcək.</p>')}
 if(a==='sessionRevoke'){let [n]=staff[+v];form('sessionRevoke','Sessiyanı ləğv et • '+esc(n),'<input type=hidden name=name value="'+esc(n)+'"><p>Bu hesab yenidən daxil olmalıdır.</p>','Təsdiqlə')}
 if(a==='account'||a==='password'){let [n,r,g,label,status,c,d,f,last,title]=staff[+v];form(a,esc(n),'<input type=hidden name=name value="'+esc(n)+'">'+(a==='password'?field('pw','password'):field('display','text',label)+'<label>Ad<input name="first" maxlength="100" value="'+esc(f)+'"></label><label>Soyad<input name="last" maxlength="100" value="'+esc(last)+'"></label>'+settingsCenter.roles(r)+settingsCenter.statuses(status)+'<label>Vəzifə<input name="jobTitle" maxlength="160" value="'+esc(title)+'"></label>'))}
 if(a==='resetTablePrefs'&&can('settings')){if(confirm('Yalnız öz cədvəl görünüşünüz sıfırlansın?')){window.tableMenu?.resetColumns(name);saveTablePreferences(settingsCenter.preferenceDefaults)}}
 if(a==='glass'&&can('settings')){localStorage.glass=localStorage.glass==='1'?'0':'1';applyAppearance(localStorage.theme);render()}
 if(a==='theme'){document.body.classList.toggle('dark');localStorage.theme=document.body.className}
 if(a==='syncNow'){lastConflict='';el.disabled=true;el.textContent='Yoxlanır…';await tick();render();if(!lastConflict)notify('Excel mənbəyi yoxlanıldı')}
 if(a==='approve')form('approveException','Yalnız yerli RFID tutuşdurması','<p>Yalnız əvvəlcədən təsdiqlənmiş xüsusi icazələri olan evin kodunu daxil edin. Fiziki icazələr dəyişmir.</p>'+field('code').replace(az.code,'Evin kodu'))
 if(a==='enroll'&&confirm('Seçilmiş reyestrin giriş şifrələri yalnız ilk giriş üçün verilən dəyişdirilən kodlardır? Yalnız mənbə təsdiqləndikdə davam edin.')){let n=await call('enrollCodes',{confirm:true});snap=null;await refresh();notify('Yeni kod sayı • '+n)}
 if(a==='source'){await call('source');snap=null;await refresh();notify('RFID mənbəyi yoxlanıldı. V5 reyestri avtomatik izlənir.')}
 if(a==='securityAudit'&&can('audit')){tab='sec';securityPanel=role==='admin'?'accounts':'history';search='';page=0;render();return}
 if(a==='securityPanel'&&can('audit')){securityPanel=v==='accounts'&&role==='admin'?'accounts':'history';search='';page=0;render();return}
 if(a==='securityReload'&&can('audit')){await securityPage();return}
 if(a==='securityRange'&&can('audit')){const end=azDate.today();const start=new Date(end+'T00:00:00Z');const days=v==='week'?6:v==='month'?29:0;start.setUTCDate(start.getUTCDate()-days);af=v==='all'?'':start.toISOString().slice(0,10);at=v==='all'?'':end;page=0;render();return}
 if(a==='staff'&&role==='admin'){staff=await call('staff');dlg.innerHTML='<h2>İstifadəçilər və səlahiyyətlər</h2><p>Yalnız proqramın yerli əməkdaş hesabları.</p><div class="actions">'+btn('user','Əməkdaş əlavə et')+btn('addAdmin','Administrator əlavə et','','soft')+btn('inviteList','Qeydiyyat müraciətləri','','soft')+'</div>'+settingsCenter.staffCards(staff.map(r=>r.map((x,i)=>i===5||i===6?azDate.timestamp(x):x)),name,btn,descriptions);settingsCenter.bindStaffFilter(dlg);dlg.showModal()}
 if(a==='grant'){let [n,r,g]=staff[+v];form('rights','İcazələr • '+esc(n),'<input type=hidden name=name value="'+esc(n)+'">'+settingsCenter.permissions(g.split(',').filter(Boolean),descriptions));settingsCenter.bindPermissions(dlg.querySelector('form'))}
 if(a==='profile'){myProfile=await call('profileInfo');form('profileSave','Mənim profilim',settingsCenter.profileFields(myProfile,role==='admin')+'<div class="actions">'+btn('change','Şifrəni dəyiş')+btn('logout','Çıxış','','soft')+'</div>');settingsCenter.bindAvatar(dlg.querySelector('form'),myProfile)}

 if(a==='missing'){onlyMissing=!onlyMissing;page=0;render()}
 if(a==='pdf'){try{await call('pdf',{index:Number(v)})}catch(e){if(dlg.open){let el=document.createElement('p');el.textContent='PDF açıla bilmədi. Faylı və qovluğu yoxlayın.';dlg.prepend(el)}else notify(e)}}
 if(['seal','openpack','preview'].includes(a))form(a,a==='seal'?'Şifrəli məlumat paketi':a==='preview'?'Excel və ixrac qovluğu':'Şifrəli paketi aç',a==='preview'?'<p>Reyestr faylını və yalnız uyğun ixraclar olan qovluğu seçin.</p>':'<p>Ən azı 12 simvol. Paketdə şəxsi məlumat var. PDF sənədləri şifrəli paketə daxildir.</p><label>Paket şifrəsi<input type=password required minlength=12 name=pw></label>','Davam et')

 if(a==='logout'){myProfile=null;back='';dlg.close();document.querySelectorAll('dialog.inspector').forEach(p=>{p.close();p.remove()});await call('logout');snap=null;grants=[];staff=[];lastConflict='';data={};pending=[];sheet=null;role=name=search=block=filter='';tab='o';page=0;await login()}
 if(a==='qualityNav'&&role==='admin'){if(!['u','rf','p','b'].includes(v))return;tab=v==='rf'?'rc':v;kind='';local=true;block='';onlyMissing=false;page=0;filter=search='';render();return}
 if(a==='nav'){if(!Object.hasOwn(labels,v)||!visible(v))return;kind=v==='z'?'Mənzillər':v==='r'?'Mədaxil':'Fakturalar';tab=v;local=false;if(v==='r')selectMonthRange(available('r').length?'archive':'current');block="";onlyMissing=false;page=0;filter=search='';render();window.scrollTo(0,0)}
 if(a==='prev'||a==='next'){if(a==='prev'&&page>0)page--;if(a==='next'&&(page+1)*size<+v)page++;if(tab==='r'&&!local&&main.querySelector('#results')){queueArchiveFill();return}render()}
 if(a==='print'&&can('export')){let old=size,n=page;printing=true;size=1e9;page=0;render();clearTimeout(timer);if(archiveSummaryPending)await archiveSummaryPending;else await fill();window.addEventListener('afterprint',()=>{printing=false;size=old;page=n;render()},{once:true});window.print()}
 if(a==='backup'||a==='export'){if(a==='export'&&(!from||!to||from>to))throw 'Tarix aralığını yoxlayın';el.textContent='Hazırlanır…';el.disabled=true;try{saved(await call(a,{from,to,block}))}finally{render()}}
 if(a==='restore')form(a,'Məlumatları arxivlə əvəz et','<p>Əvvəlcə cari baza arxivlənəcək. Hesablar və audit qalacaq.</p>'+field('path'),'Bərpa et')
 if(a==='change')form(a,'Yeni şifrə',field('old','password')+field('pw','password'))


 if((a==='user'||a==='addAdmin')&&role==='admin'){const isAdmin=a==='addAdmin';form('user',isAdmin?'Yeni administrator':'Yeni əməkdaş',settingsCenter.newAccountFields(isAdmin,field,descriptions),isAdmin?'Administrator yarat':'Əməkdaş yarat');const accountForm=dlg.querySelector('form');accountForm.dataset.accountKind=isAdmin?'admin':'employee';settingsCenter.bindPermissions(accountForm)}
 if(a==='edit'){back=v;let r=data.u.find(x=>x[0]===v);form(a,'Mənzil məlumatları',keys.map((k,i)=>({0:'<h3>Əmlak</h3>',4:'<h3>Ünvan və vəziyyət</h3>',10:'<h3>Sakin və əlaqə</h3>'}[i]||'')+field(k,'text',r[i],[0,1,4,6].includes(i))).join(''));dlg.querySelector('input').readOnly=true}
 if(a==='unit')form(a,'Yeni mənzil',keys.map((k,i)=>({0:'<h3>Əmlak</h3>',4:'<h3>Ünvan və vəziyyət</h3>',10:'<h3>Sakin və əlaqə</h3>'}[i]||'')+field(k,'text','',[0,1,4,6].includes(i))).join(''))
 if(a==='read'){sheet=await call('read');if(sheet?.length)mapping()}
 if(a==='bill')form(a,'Bütün aktiv tariflər üzrə',field('period','month',mo)+field('issued','date',today)+field('due','date',today),'Fakturaları yarat')
 if(['pay','service'].includes(a)&&v&&dlg.open)back=v
 if(a==='pay')form(a,'Ödəniş • əvvəl ən köhnə borc',field('unit','text',v)+field('payer')+field('amount')+field('day','date',today)+field('method',['Nağd','Bank','Terminal','Digər'])+field('ref')+field('id','text','',false)+field('note','text','',false),'Ödənişi qeyd et')
 if(a==='service')form(a,'Aylıq tarif',field('unit','text',v)+field('title','text','Bina xidməti')+field('amount')+field('start','month',mo)+field('finish','month','',false))
 if(a==='t'&&(can('invoice')||can('rates.edit')))form('end','Tarifi bitir #'+Number(v),'<input type=hidden name=id value="'+Number(v)+'">'+field('finish','month',mo))
 if(a==='p'){let r=data.p.find(x=>x[0]==v);let h=table('x',data.x.filter(x=>x[0]==v))
 if(can('reverse')&&r[5]==='Aktiv')form('reverse','Qəbz #'+Number(v),h+'<input type=hidden name=id value="'+Number(v)+'">'+field('reason'),'Ödənişi ləğv et')
 else{dlg.innerHTML=h;dlg.dataset.tableRefresh=JSON.stringify(['p',v]);dlg.showModal()}}
 if(a==='u'||a==='d'){
  const currentView=main.firstElementChild
  const r=data.u.find(x=>x[0]===v)
  const connections=await related(v,!r)
  if(!currentView?.isConnected)return
  if(!r){
   if(!connections)throw 'Mənzil profili tapılmadı'
   dlg.innerHTML='<h2>Mənzil ID '+esc(v)+'</h2><p>Portal və Excel arxivi · yalnız baxış</p>'+connections
  }else{
   const bills=data.b.filter(x=>x[1]===v)
   dlg.innerHTML='<h2>Mənzil ID '+esc(v)+' • Evin kodu '+esc(r[1]||'—')+'</h2><nav>'+
    (can('edit')&&can('accounts')&&can('units')?btn('edit','Düzəliş',v):'')+
    (can('pay')?btn('pay','Yerli ödəniş',v):'')+
    (can('invoice')||can('rates.create')?btn('service','Tarif',v):'')+'</nav>'+
    connections+profileData(v,r,bills)
  }
  dlg.scrollTop=0
  if(!dlg.open)dlg.showModal()
 }
 }catch(e){notify(e)}
}
let pending=[]
document.onsubmit=async e=>{
 e.preventDefault();let el=e.target,op=el.dataset.op,v=Object.fromEntries(new FormData(el)),button=el.querySelector('button:not([type=button])')
 if(button.disabled)return;button.disabled=true
 const status=el.querySelector('[role=alert]'),caption=button.textContent
 if(status){status.textContent='';button.textContent='Yoxlanılır…';el.setAttribute('aria-busy','true')}
 try{
 if(op==='registrationRequest'){if(v.pw!==v.confirmPw)throw 'Şifrələr eyni olmalıdır.';await call(op,v);authMode='activate';paintAuth();notify('Müraciət göndərildi. Administratorun təsdiqini və aktivləşdirmə kodunu gözləyin.');return}
 if(op==='recoveryRequest'){await call(op,v);authMode='login';paintAuth();notify('Müraciət qəbul edildi. Hesab mövcuddursa administratora təqdim olunacaq.');return}
 if(op==='registerInvite'){const username=await call(op,{invite:authUi.code(el)});authMode='login';paintAuth();main.querySelector('input[name=name]').value=String(username);notify('Hesab aktivləşdirildi. Seçdiyiniz şifrə ilə daxil olun.');return}
 if(op==='login'||op==='init'){
  if(op!=='login'&&v.pw!==v.confirmPw)throw 'Şifrələr eyni olmalıdır.'
  if(op==='init')await call(op,{name:v.name,pw:v.pw})
  role=await call('login',{name:v.name.trim(),pw:v.pw});name=v.name.trim()
  if(op==='login'&&v.rememberName)localStorage.setItem('rahat.rememberName',name);else if(op==='login')localStorage.removeItem('rahat.rememberName')
  grants=await call('me');applyTablePreferences();tab=visible('o')?'o':visible('u')?'u':'z';local=false;await refresh();return
 }
 if(op==='inviteCreate'){v.rights=new FormData(el).getAll('right');inviteResult(await call(op,v));return}
 if(op==='pay'&&!confirm(v.unit+' • '+v.payer+' • '+v.amount+' ₼ • '+v.method+' • '+v.ref+'\nÖdənişi təsdiqləyirsiniz?'))return
 if(op==='reverse'&&!confirm('Ödəniş ləğv edilsin?'))return
 if(op==='map'||op==='unit'){
 pending=op==='map'?sheet.slice(1).filter(r=>r.some(Boolean)).map(r=>keys.map((_,i)=>r[v[i]]||'')):[keys.map(k=>v[k].trim())]
 let ids=new Set(data.u.map(x=>x[0])),codes=new Set(data.u.map(x=>x[1]))
 if(!pending.length)throw 'Boş siyahı'
 pending.forEach((r,i)=>{if([0,1,4,6].some(j=>!r[j])||ids.has(r[0])||codes.has(r[1]))throw 'Təkrar ID / kod və ya boş sahə • sətir '+(i+2);ids.add(r[0]);codes.add(r[1])})
 form('import',pending.length+' mənzil • ilk 20 sətir',table('u',pending.slice(0,20)),'Təsdiqlə');return
 }
 if(op==='rights'||op==='user')v.rights=new FormData(el).getAll('right')
 if(op==='sessionPolicy'){v.hours=Number(v.hours);if(!confirm('Sessiya müddəti dəyişsin və cari sessiya ləğv edilsin?'))return}
 if(op==='sessionRevoke')v.confirm=true
 if(op==='approveException')v.confirm=true
 if(op==='account'){v.status=Number(v.status);if(v.role==='admin'&&!confirm('Bu hesab administrator səlahiyyəti alacaq. Təsdiq edirsiniz?'))return}
 if(op==='user'&&v.role==='admin'&&!confirm('Yeni administrator bütün sistem icazələrinə malik olacaq. Təsdiq edirsiniz?'))return
 if(op==='restore'){if(!confirm('Cari uçot ehtiyat nüsxədəki məlumatlarla əvəz ediləcək. Davam edilsin?')){button.disabled=false;return}v.confirm=true}
 if(op==='commit')v.confirm=true
 if(op==='openpack'){button.textContent='İcra edilir…'
 let result=await call(op,v)
 form('commit','Məlumat paketi • yalnız boş bazaya','<p>Bu kompüterdəki müvəqqəti ilk giriş paketdəki əməkdaş hesabları ilə əvəzlənəcək. Daxil olmaq üçün köçürülmüş administrator hesabından istifadə edin.</p>'+field('pw','password').replace(az.pw,'Paket şifrəsini təkrarlayın')+'<p>'+Object.entries(result.counts).map(([k,v])=>esc(k)+' • '+Number(v)).join('　')+'</p>','Köçürməni təsdiqlə');return}
 if(op==='seal'){button.textContent='İcra edilir…';saved(await call(op,v));return}
 if(['commit','restore','approveException'].includes(op))snap=null
 if(op==='edit')v.row=keys.map(k=>v[k].trim())
 if(op==='import')v.rows=pending
 if(v.amount){if(!/^\d{1,8}([.,]\d{1,2})?$/.test(v.amount))throw 'Məbləğ düzgün deyil';v.amount=Math.round(Number(v.amount.replace(',','.'))*100)}
 button.textContent='İcra edilir…';let res=await call(op,v);if(op==='profileSave'){myProfile=res;res=null}if(op==='change'||op==='sessionPolicy'&&v.name===name){await call('logout');dlg.close();snap=null;data={};role=name='';staff=[];grants=[];myProfile=null;await login();return}back='';dlg.close();if(res==='SWITCH'){data={};snap=null;role=name='';staff=[];grants=[];myProfile=null;await login();return}sheet=null;pending=[];notify('Saxlandı '+(res||''));await refresh()
  }catch(err){if(status){status.textContent=op==='registerInvite'?'Aktivləşdirmə alınmadı. Kodu yoxlayın; çox cəhd etmisinizsə 5 dəqiqə gözləyin.':op==='init'&&String(err).includes('Şifrələr eyni')?'Şifrələr eyni olmalıdır.':String(err).includes('Giriş alınmadı')?'Giriş alınmadı. İstifadəçi adını və şifrəni yoxlayın.':'Əməliyyat tamamlanmadı. Daxil etdiyiniz məlumatları yoxlayın.'}
 else if(dlg.open){dlg.querySelector('.error')?.remove();let p=document.createElement('p');p.className='error';p.textContent=err;dlg.append(p)}else notify(err)}finally{button.disabled=false;el.removeAttribute('aria-busy');button.textContent=caption}
}
document.onchange=e=>{if(!role||main.dataset.page==='auth'||e.target.closest('.corporate-auth'))return;let {id,value:v}=e.target;if(!id)return;if(id==='af')af=azDate.parse(v);if(id==='at')at=azDate.parse(v);if(id==='auditCategory')auditCategory=['security','work'].includes(v)?v:'';if(id==='securityEvent')securityEvent=Object.hasOwn(securityEvents,v)?v:'';if(['tableDensity','tableZebra','defaultRows'].includes(id)&&can('settings')){saveTablePreferences({...tablePreferences,...(id==='tableDensity'?{density:v}:id==='tableZebra'?{zebra:v==='1'}:{rows:Number(v)})});return}if(id==='fontScale'){localStorage.fontScale=v.slice(0,-1);document.documentElement.dataset.scale=localStorage.fontScale;return}if(id==='theme'){applyAppearance({'Açıq':'','Tünd':'dark','Matrix':'matrix','Mavi':'blue'}[v]);return}if(id==='kind'){kind=available(tab).find(x=>x===v)||available(tab)[0]||'';onlyMissing=false;search=''}if(id==='block')block=[...new Set((data.u||[]).map(r=>r[4]))].find(x=>x===v)||'';if(id==='size'){size=+v||1e9;if(tab==='r'&&!local&&main.querySelector('#results')){size=Math.min(size,200);page=0;queueArchiveFill();return}}if(id==='filter')filter=v;if(id==='from')from=azDate.parse(v);if(id==='to')to=azDate.parse(v);if(id==='search')return;page=0;render()}
function updateSearch(input){
 const {value,selectionStart,selectionEnd,selectionDirection}=input
 search=value;page=0;if(tab==='r'&&!local&&main.querySelector('#results')){queueArchiveFill();return}render()
 const next=document.querySelector('#search')
 if(next){next.focus();next.setSelectionRange(selectionStart,selectionEnd,selectionDirection)}
}
document.oninput=e=>{if(e.target.id==='search'&&!e.isComposing)updateSearch(e.target);if(e.target.id==='settingsSearch'){const term=e.target.value.toLocaleLowerCase('az');let visible=0;main.querySelectorAll('.settings-tile').forEach(tile=>{tile.hidden=!tile.textContent.toLocaleLowerCase('az').includes(term);if(!tile.hidden){visible++;tile.querySelector('.settings-symbol').textContent=String(visible).padStart(2,'0')}});main.querySelector('.settings-empty').hidden=visible>0}}
document.addEventListener('compositionend',e=>{if(e.target.id==='search'&&e.target.isConnected)updateSearch(e.target)})
new MutationObserver(()=>{if(dlg.childElementCount&&!dlg.querySelector('.dismiss'))dlg.insertAdjacentHTML('afterbegin','<button type="button" class="dismiss" aria-label="Bağla" data-a="close">×</button>')}).observe(dlg,{childList:true})
Object.assign(descriptions,{reveal:'İlkin kod',infrastructure:'İnfrastruktur',...Object.fromEntries(['bills','rates','debt','payments','units','accounts','infrastructure','cards','audit'].flatMap((k,i)=>['view','create','edit','export'].map((x,j)=>[k+'.'+x,['Faktura','Tarif','Borc','Ödəniş','Mənzil','Hesab','İnfrastruktur','RFID','Audit'][i]+' • '+['Baxış','Yarat','Düzəliş','İxrac'][j]])).filter(([k])=>["units","accounts","pdf","reveal","cards","infrastructure","payments","pay","invoice","reverse","report","export","audit","settings","backup","edit","bills.view","debt.view","rates.view","cards.export","payments.export","bills.export","debt.export","units.export","audit.export","accounts.export","infrastructure.export","rates.export","units.create","rates.create","rates.edit","bills.create"].includes(k)))})
applyAppearance(localStorage.theme||'');login().catch(notify)

// Table context actions reuse the exact existing, permission-checked application actions.
function tableDispatch(action,value){
 const button=document.createElement('button')
 button.type='button';button.hidden=true;button.dataset.a=action;button.dataset.v=String(value)
 document.body.append(button);button.click();button.remove()
}
function tableExportAllowed(t){
 const key=t.dataset.tableKey||''
 if(key.startsWith('archive:')){
  const k=key.slice(8)
  const perm=({'Fakturalar':'bills.export','Borclar':'debt.export','Tutuşdurma':'debt.export','Mədaxil':'payments.export','Əlaqələr':'payments.export','Bölgü':'payments.export','Xidmətlər':'rates.export','Mənzillər':'units.export','Əmlaklar':'units.export','Mərtəbələr':'units.export','Sakinlər':'accounts.export','Sakin hesabları':'accounts.export','Hesab girişləri':'accounts.export','RFID kartları':'cards.export','Əlavə RFID kartları':'cards.export','Admin kartları':'cards.export','Əməliyyat jurnalı':'cards.export','Cihazlar':'infrastructure.export','Giriş qrupları':'infrastructure.export','Sistem strukturu':'infrastructure.export','Hesabat':'export'})[k]
  return !!perm&&(can(perm)||can('export')&&can('report')&&['Fakturalar','Borclar','Tutuşdurma','Mədaxil','Xidmətlər','Əlaqələr','Bölgü'].includes(k))
 }
 const perm=({'local:u':'units.export','local:d':'debt.export','local:b':'bills.export','local:p':'payments.export','local:x':'payments.export','local:t':'rates.export','local:h':'audit.export','local:rfidLog':'cards.export'})[key]
 return !!perm&&(can('export')||can(perm))
}
window.tableContextActions={
 currentUser:()=>name,
 notify,
 rowActions(t,row){
  if(t.closest('form'))return []
  const key=t.dataset.tableKey||'',id=row.dataset.rowKey||'',items=[]
  const relatedButton=row.querySelector('button[data-a=u],button[data-a=d]')
  if(relatedButton&&can('units'))items.push({label:'Əlaqəli mənzil məlumatları',run:()=>relatedButton.click()})
  if(key==='local:u'&&id&&data.u.some(r=>String(r[0])===id)&&can('units')&&can('accounts')&&can('edit')){
   items.push({label:'Redaktə et',run:()=>tableDispatch('edit',id)})
  }
  if(key==='local:p'&&id&&data.p.some(r=>String(r[0])===id)){
   const item=data.p.find(r=>String(r[0])===id)
   items.push({label:can('reverse')&&item[5]==='Aktiv'?'Ödənişə bax / ləğv et':'Ödənişə bax',run:()=>tableDispatch('p',id)})
  }
  if(key==='local:t'&&id&&(can('invoice')||can('rates.edit'))&&data.t.some(r=>String(r[0])===id))items.push({label:'Tarifi bitir',run:()=>tableDispatch('t',id)})
  const allocation=row.querySelector('button[data-a=allocation]')
  if(allocation)items.push({label:'Ödəniş bölgüsünə bax',run:()=>allocation.click()})
  return items
 },
 canExport:tableExportAllowed,
 async exportRow(t,values){
  if(!tableExportAllowed(t))throw Error('İxrac icazəsi yoxdur')
  const path=await call('tableRowExport',{table:t.dataset.tableKey,headers:values.map(x=>x.header),row:values.map(x=>x.value)})
  if(document.querySelector('dialog[open]'))notify('Excel saxlandı: '+path);else saved(path)
 },
 canSearch(t){return !t.closest('dialog')&&!!main.querySelector('#search')},
 search(value){search=String(value).trim();page=0;block=filter='';onlyMissing=false;if(tab==='h'){af=at=''}render()},
 canRefresh(t){const modal=t.closest('dialog');return !t.closest('form')&&(!modal||!!modal.dataset.tableRefresh)},
 async refresh(t){
  const modal=t.closest('dialog'),marker=modal?.dataset.tableRefresh
  if(t.closest('#rfidRegistration')){await rfidRegistration.reload();notify('Cədvəl yeniləndi');return}
  if(marker){
   const [a,v]=JSON.parse(marker)
   if(a==='allocation'){modal.close();await detailsPanel(a,v);return}
   snap=null;await refresh();tableDispatch(a,v)
  }else{snap=null;await refresh()}
  notify('Cədvəl yeniləndi')
 }
}