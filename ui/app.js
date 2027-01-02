function glassAmount(value=localStorage.getItem('rahat.glassOpacity')){
 const numeric=value===null||value===''?12:Number(value)
 return Number.isFinite(numeric)?Math.min(35,Math.max(0,Math.round(numeric))):12
}
function applyGlassAmount(value=glassAmount()){
 const amount=glassAmount(value)
 document.documentElement.style.setProperty('--glass-opacity',(100-amount)+'%')
 document.documentElement.style.setProperty('--glass-tint',amount+'%')
 const range=document.getElementById('glassOpacity'),output=document.getElementById('glassOpacityValue')
 if(range){range.value=String(amount);range.setAttribute('aria-valuetext',amount+'%')}
 if(output)output.textContent=amount+'%'
}
function applyAppearance(value){
 document.documentElement.dataset.scale=['90','100','110','120','130'].includes(localStorage.fontScale)?localStorage.fontScale:'100'
 if(!['dark','matrix','blue'].includes(value))value=''
 document.body.className=value==='matrix'?'dark matrix':value
 localStorage.theme=value
 let glass=localStorage.glass==='1'&&!matchMedia('(forced-colors: active), (prefers-reduced-transparency: reduce)').matches
 applyGlassAmount();document.body.classList.toggle('glass',glass);document.body.classList.remove('native');window.__TAURI__.core.invoke('appearance',{glass:false,dark:['matrix','dark'].includes(value)}).catch(()=>{})
}
let tablePreferences={...settingsCenter.preferenceDefaults};
function applyTablePreferences(){tablePreferences=settingsCenter.loadPreferences(name);document.documentElement.dataset.density=tablePreferences.density;document.documentElement.dataset.zebra=tablePreferences.zebra?'1':'0';size=tablePreferences.rows;page=0}
function saveTablePreferences(value){tablePreferences=settingsCenter.savePreferences(name,value);applyTablePreferences();render()}
let myProfile=null;let grants=[],syncing=false,lastConflict='',staff=[]
const can=k=>role==='admin'||(!['audit','audit.export'].includes(k)&&grants.includes(k))
const descriptions={units:'Mənzillər',accounts:'Sakin hesabları',pdf:'PDF (hesablarla)',cards:'RFID baxış',payments:'Ödəniş tarixçəsi',pay:'Ödəniş yaz',invoice:'Tarif və faktura',reverse:'Ləğv',report:'Hesabat və maliyyə tarixçəsi',export:'İxrac və çap',audit:'Audit',settings:'Yerli görünüş sazlamaları',backup:'Tam baza arxivi • məxfi',edit:'Mənzil düzəlişi (mənzil və hesablarla)'}
const visible=k=>['rc','platform'].includes(k)?role==='admin':available(k).length>0||(k==='rf'&&role==='admin')||({a:true,about:true,z:true,h:role==='admin',sec:role==='admin',db:can('backup'),quality:role==='admin',integrations:role==='admin',support:true,o:can('report'),r:can('report'),u:can('units'),b:can('invoice')||can('report'),t:can('invoice')||can('report'),p:can('payments')||can('report')||can('pay'),d:can('report')&&can('units')})[k]
async function tick(){
 if(role!=='admin'||syncing||signingOut||!snap?.sync)return
 const epoch=sessionEpoch;syncing=true
 try{
 let changed=await call('refresh');if(epoch!==sessionEpoch||signingOut)return
 if(changed||lastConflict){const next=await call('snapshot');if(epoch!==sessionEpoch||signingOut)return;snap=next;lastConflict='';if(['z','rf','a','o','r'].includes(tab)&&!dlg.open)render();if(tab==='rc')rfidRegistration.reload()}
 }catch(e){if(epoch===sessionEpoch&&!signingOut&&!lastConflict){lastConflict='Yenilənmə gözləyir • '+String(e);if(['z','rf','a','o'].includes(tab))render()}}
 finally{syncing=false}
}
setInterval(async()=>{
 if(!role||signingOut)return
 const epoch=sessionEpoch
 try{
 let current=await call('me');if(epoch!==sessionEpoch||signingOut)return
 if([...current].sort().join()!==[...grants].sort().join()){dlg.close();document.querySelectorAll('dialog.inspector').forEach(p=>{p.close();p.remove()});await call('logout');snap=null;role='';data={};staff=[];myProfile=null;await login();return}

 }catch(e){if(epoch!==sessionEpoch||signingOut)return;if(String(e).includes('SESSION_EXPIRED')||String(e).includes('Sessiya bağlanıb')||String(e).includes('Giriş tələb olunur')){dlg.close();document.querySelectorAll('dialog.inspector').forEach(p=>{p.close();p.remove()});try{await call('logout')}catch(_){};snap=null;grants=[];staff=[];data={};role=name='';myProfile=null;await login();}}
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
const navPaths={
 platform:'M2 21h20 M3 21V8l6-3v16 M15 21V2l6 3v16 M9 21V12h6v9 M5.5 11h1 M5.5 15h1 M17.5 7h1 M17.5 11h1 M17.5 15h1',
 o:'M3 3h18v18H3z M3 9h18 M9 9v12 M12 17l3-3 2 2 3-4',
 z:'M8 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z M2 21v-2a6 6 0 0 1 12 0v2 M17 5a4 4 0 0 1 0 7 M17 15a5 5 0 0 1 5 5v1',
 u:'M2 21h20 M4 21V10l8-7 8 7v11 M9 21v-7h6v7 M7 11h2 M15 11h2',
 rc:'M3 5h18v14H3z M3 10h18 M7 14h4 M17 12v6 M14 15h6',
 rf:'M3 5h18v14H3z M7 10h3v4H7z M14 10a3 3 0 0 1 0 4 M16 8a6 6 0 0 1 0 8',
 infra:'M3 3h18v7H3z M3 14h18v7H3z M6 6.5h.1 M6 17.5h.1 M10 6.5h7 M10 17.5h7 M12 10v4',
 t:'M7 3h10v4H7z M5 5H3v16h18V5h-2 M7 12l2 2 3-4 M14 12h4 M7 17h11',
 b:'M5 3h14v18l-3-2-4 2-4-2-3 2z M9 7h6 M9 11h6 M9 15h3 M15 15h1',
 p:'M4 6h16v12H4z M4 9h16 M7 14h4 M15 14l2 2 4-5',
 d:'M12 3 2 21h20z M12 9v5 M12 17h.1',
 r:'M4 4h16v17H4z M4 9h16 M8 2v4 M16 2v4 M8 17v-3 M12 17v-5 M16 17v-2',
 h:'M7 3h10v4H7z M7 5H4v16h16V5h-3 M8 11h1 M12 11h5 M8 15h1 M12 15h5 M8 19h1 M12 19h5',
 a:'M10 2h4l1 3 3 1 3-1 2 4-2 2v2l2 2-2 4-3-1-3 1-1 3h-4l-1-3-3-1-3 1-2-4 2-2v-2L1 9l2-4 3 1 3-1z M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6',
 about:'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18 M12 11v6 M12 7h.1'
}
function navIcon(k){return '<svg class="nav-icon" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="'+navPaths[k]+'"/></svg>'}
let sidebarCompact=localStorage.getItem('ri.sidebar.compact')==='1'
function sideMenu(){
 const groups=[['',['o','platform']],['Sakinlər və əmlak','zu'],['RFID və infrastruktur',['rc','rf','infra']],['Maliyyə','tbpd'],['Hesabat və audit','rh'],['Sistem',['a','about']]]
 return groups.map(([title,items])=>{
  const links=Array.from(items).filter(visible).map(k=>{const selected=k===tab||k==='a'&&['sec','db','quality','integrations','support'].includes(tab);return '<button type="button" data-a="nav" data-v="'+k+'" class="nav-link '+(selected?'active':'')+'" title="'+esc(labels[k])+'" aria-label="'+esc(labels[k])+'"'+(selected?' aria-current="page"':'')+'>'+navIcon(k)+'<span>'+esc(labels[k])+'</span></button>'}).join('')
  return links&&('<div class="nav-group">'+(title?'<small>'+title+'</small>':'')+links+'</div>')
 }).join('')
}
function syncSidebar(){
 main.toggleAttribute('data-sidebar-compact',sidebarCompact)
 const toggle=main.querySelector('[data-a="sidebarToggle"]');if(toggle){toggle.setAttribute('aria-expanded',String(!sidebarCompact));toggle.title=sidebarCompact?'Menyunu genişləndir':'Menyunu yığ';toggle.setAttribute('aria-label',toggle.title)}
 const mode=main.querySelector('#sidebarMode');if(mode)mode.value=sidebarCompact?'compact':'expanded'
}
function decorateWorkspace(){
 syncSidebar()
 const context=main.querySelector('.workspace-context')
 if(context){const names=[...new Set((data.u||[]).map(r=>String(r[2]||'')).filter(Boolean))],scoped=(tab==='o'||localScopePage())?scopeLabel():'';context.textContent='Rahat İdarə / '+(scoped|| (names.length===1?names[0]:names.length>1?names.length+' kompleks / MTK':'İdarəetmə'))}
 const mode=main.querySelector('.workspace-mode');if(mode)mode.textContent=isolated?'Sınaq mühiti':available(tab).length&&!local?'Portal arxivi':['a','about','sec','db','quality','integrations','support','h'].includes(tab)?'Sistem':'Yerli uçot'
 hydrateWorkspaceFooter()

}

const previewSections=[
 ['Təşkilat və komplekslər','Holdinq, MTK və yaşayış komplekslərinin ayrı idarəetməsi',[
 ['Holdinqlər','Təşkilat adı · VÖEN · əlaqə · brend · status'],
 ['Təşkilatlar / MTK','Holdinq seçimi · təşkilat növü · hüquqi məlumat · məsul şəxs'],
 ['Komplekslər','Təşkilat · kompleks adı · ünvan · tikinti / istismar statusu'],
 ['Brend və ilkin konfiqurasiya','Şirkət adı · proqram adı · kompleks adı · loqo']]],
 ['Bina strukturu','Hər kompleks üçün sərbəst struktur və kodlaşdırma',[
 ['Binalar və bloklar','Kompleks · bina adı · blok sayı · mərtəbə planı'],
 ['Mərtəbələr və əmlak','Blok · mərtəbə · yaşayış / qeyri-yaşayış · mənzil'],
 ['Kodlaşdırma qaydaları','Prefiks · bina / blok · mərtəbə · nömrə · unikal kod']]],
 ['Maliyyə və hesabat','Təşkilat daxilində müqayisə, fərqli holdinqlər ayrı qalır',[
 ['Tarif və xidmətlər','Kompleks · xidmət · hesablanma üsulu · tarif dövrü'],
 ['Müqayisəli hesabat','Kompleks · dövr · gəlir · borc · cihaz vəziyyəti'],
 ['Xərclər və planlama','Kateqoriya · məsul şəxs · büdcə · faktiki xərc']]],
 ['Cihazlar və istismar','Hər bir obyektin infrastrukturunu ayrıca idarə etmək',[
 ['Avadanlıq reyestri','Kompleks · cihaz növü · yer · şəbəkə · vəziyyət'],
 ['Giriş nəzarəti','Blok · giriş nöqtəsi · kart kateqoriyası · icazə'],
 ['Texniki xidmət','Avadanlıq · servis tarixi · məsul şəxs · vəziyyət']]],
 ['Sistem və lisenziya','Məhdud giriş, təhlükəsiz bağlantı və kommersiya istifadəsi',[
 ['İstifadəçilər və rollar','Təşkilat · rol · kompleks səlahiyyəti · hesab statusu'],
 ['Server və ehtiyat nüsxə','Server / işçi stansiyası · bağlantı · ehtiyat nüsxə'],
 ['Lisenziya idarəetməsi','Müştəri · lisenziya planı · müddət · istifadə hüququ']]]
]
function mountPlatformPreview(root){
 if(!root)return
 const node=(tag,text,cls)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;if(cls)e.className=cls;return e}
 const units=data.u||[],hierarchy=new Map()
 let catalog=null,catalogRequest=null
 async function loadCatalog(){
  if(catalog)return catalog
  if(!catalogRequest)catalogRequest=call('platformCatalog').then(value=>{
   if(!Array.isArray(value?.organizations)||!Array.isArray(value?.complexes)||!Array.isArray(value?.structure)||!Array.isArray(value?.floors)||!Array.isArray(value?.properties))throw Error('Kompleks reyestri alına bilmədi.')
   return catalog=value
  }).finally(()=>catalogRequest=null)
  return catalogRequest
 }
 for(const r of units){const name=String(r[2]||'Təyin edilməyib');if(!hierarchy.has(name))hierarchy.set(name,[]);hierarchy.get(name).push(r)}
 const banner=node('article',undefined,'report-hero'),left=node('div');left.append(node('small','RAHAT İDARƏ · ƏMLAK İDARƏETMƏSİ'),node('h2','Komplekslər və bina strukturu'),node('p','Mövcud kompleksləri seçin, bina və bloklar üzrə əmlaka baxın.'));banner.append(left,node('span','İdarəetmə','settings-badge'));root.replaceChildren(banner)
 const layout=node('div',undefined,'platform-layout'),menu=node('nav',undefined,'platform-menu'),content=node('div',undefined,'platform-content');menu.setAttribute('aria-label','İdarəetmə kateqoriyaları');layout.append(menu,content);root.append(layout)
 function selectMenu(index){content.dataset.category=String(index+1);for(const [i,b] of [...menu.children].entries()){b.setAttribute('aria-pressed',String(i===index));b.classList.toggle('active',i===index)}}
 function directory(){
  selectMenu(0);const head=node('div',undefined,'report-subheading');head.append(node('h3','Komplekslər reyestri'),node('p','Mövcud yerli reyestr məlumatları'))
  const grid=node('div',undefined,'platform-grid')
  if(catalog){
   for(const entry of catalog.complexes){
    const card=node('article',undefined,'platform-tile complex-directory-card'),summary=node('div',undefined,'complex-summary')
    card.append(node('h3',entry.name),node('p',entry.organization+' · '+entry.code))
    for(const [label,value] of [['Binalar',entry.buildings],['Bloklar',entry.blocks],['Əmlak',entry.units]]){const stat=node('div');stat.append(node('strong',String(value)),node('span',label));summary.append(stat)}
    const open=node('button','Struktura bax','soft');open.type='button';open.onclick=()=>catalogStructure(entry);card.append(summary,open);grid.append(card)
   }
  }else for(const [name,rows] of hierarchy){const card=node('article',undefined,'platform-tile complex-directory-card');const counts=[['Binalar',new Set(rows.map(r=>r[3])).size],['Bloklar',new Set(rows.map(r=>JSON.stringify([r[3],r[4]]))).size],['Əmlak',rows.length]]
   card.append(node('h3',name),node('p','Mövcud kompleks'));const summary=node('div',undefined,'complex-summary');for(const [label,value] of counts){const stat=node('div');stat.append(node('strong',String(value)),node('span',label));summary.append(stat)}card.append(summary);const open=node('button','Struktura bax','soft');open.type='button';open.onclick=()=>structure(name,rows);card.append(open);grid.append(card)}
  if(!(catalog?catalog.complexes.length:hierarchy.size))grid.append(node('article',catalog?'Hələ kompleks qeyd edilməyib.':'Kompleks reyestri yüklənir…','platform-tile'))
  const overview=node('article',undefined,'report-panel complex-overview-panel'),summaryHeading=node('div',undefined,'report-subheading');summaryHeading.append(node('h3','Bina və blokların ümumi reyestri'),node('p','Mövcud komplekslərin faktiki məlumatları.'));overview.append(summaryHeading)
 const overviewTable=node('table'),overviewHead=node('thead'),overviewRow=node('tr');for(const name of ['Kompleks','Bina','Blok','Əmlak sayı'])overviewRow.append(node('th',name));overviewHead.append(overviewRow);overviewTable.append(overviewHead);const overviewBody=node('tbody'),groups=new Map()
 for(const row of units){const key=JSON.stringify([row[2]||'—',row[3]||'—',row[4]||'—']);groups.set(key,(groups.get(key)||0)+1)}
 for(const [key,count] of groups){const tr=node('tr');for(const value of [...JSON.parse(key),count])tr.append(node('td',String(value)));overviewBody.append(tr)}
 overviewTable.append(overviewBody);const tableWrap=node('div',undefined,'report-table');if(groups.size)tableWrap.append(overviewTable);else tableWrap.append(node('p','Hələ struktur məlumatı yoxdur.'));overview.append(tableWrap);window.tableMenu?.mountCompactTable(tableWrap)
 content.replaceChildren(head,grid,overview)
 }
 function catalogStructure(entry){
  const header=node('div',undefined,'complex-structure-head'),back=node('button','Komplekslərə qayıt','soft');back.type='button';back.onclick=directory;header.append(node('h3',entry.name),back)
  const panel=node('article',undefined,'report-panel'),wrap=node('div',undefined,'report-table'),table=node('table'),thead=node('thead'),hrow=node('tr'),tbody=node('tbody')
  for(const field of ['Bina','Blok','Mərtəbə sayı','Əmlak sayı'])hrow.append(node('th',field));thead.append(hrow);table.append(thead,tbody)
  const rows=catalog.structure.filter(row=>row.complexId===entry.id)
  for(const row of rows){const tr=node('tr');for(const item of [row.building,row.block||'—',row.floors,row.units])tr.append(node('td',String(item)));tbody.append(tr)}
  if(rows.length)wrap.append(table);else wrap.append(node('p','Bu kompleksdə hələ bina yaradılmayıb.'))
  panel.append(header,wrap);content.replaceChildren(panel);window.tableMenu?.mountCompactTable(wrap)
 }
 function structure(name,rows){
  const header=node('div',undefined,'complex-structure-head'),back=node('button','Komplekslərə qayıt','soft');back.type='button';back.onclick=directory;header.append(node('h3',name),back)
  const table=node('table'),thead=node('thead'),hrow=node('tr');for(const field of ['Bina','Blok','Mərtəbə sayı','Əmlak sayı'])hrow.append(node('th',field));thead.append(hrow);table.append(thead)
  const grouped=new Map();for(const r of rows){const key=JSON.stringify([r[3]||'—',r[4]||'—']);if(!grouped.has(key))grouped.set(key,[]);grouped.get(key).push(r)}
  const tbody=node('tbody');for(const [key,entries] of grouped){const tr=node('tr'),parts=JSON.parse(key);for(const value of [...parts,new Set(entries.map(r=>r[5])).size,entries.length])tr.append(node('td',String(value)));tbody.append(tr)}table.append(tbody);const wrap=node('div',undefined,'report-table');wrap.append(table);const panel=node('article',undefined,'report-panel');panel.append(header,wrap);content.replaceChildren(panel);window.tableMenu?.mountCompactTable(wrap)
 }
 function brandingForm(form){
  const header=node('div',undefined,'report-subheading');header.append(node('h3','Şirkət və proqram kimliyi'),node('p','Şirkətin loqosunu, proqram adını və kompleksin adını fərdiləşdirin. Dəyişiklik yalnız bu önizləmədə görünür.'))
  const fields=node('div',undefined,'preview-form-grid branding-fields'),inputs={},defaults={company:'Cahan İnşaat',product:'Rahat İdarə',complex:[...hierarchy.keys()][0]||''}
  for(const [key,label,placeholder] of [['company','Şirkətin göstərilən adı','Şirkət adı'],['product','Proqramın görünən adı','Məsələn, X şəhəri'],['complex','Kompleksin adı','Kompleks adı']]){const wrapper=node('label',label),input=node('input');input.type='text';input.maxLength=100;input.placeholder=placeholder;input.value=defaults[key];input.autocomplete='off';inputs[key]=input;wrapper.append(input);fields.append(wrapper)}
  const logoLabel=node('div',undefined,'branding-logo-control'),file=node('input'),pick=node('button','Loqo seç','soft'),fileName=node('span','Fayl seçilməyib','branding-file-name');logoLabel.append(node('span','Şirkət loqosu'));file.type='file';file.accept='image/png,image/jpeg,image/webp';file.hidden=true;pick.type='button';pick.onclick=()=>file.click();const picker=node('div',undefined,'branding-picker');picker.append(pick,fileName);logoLabel.append(file,picker,node('small','PNG, JPG və ya WebP · maksimum 2 MB'));fields.append(logoLabel)
  const note=node('p','Loqo seçilməyib; mövcud loqo önizləmədə istifadə edilir.','muted');note.setAttribute('role','status')
  const examples=node('div',undefined,'branding-examples'),brands=[]
  for(const [title,cls] of [['Giriş paneli','branding-login'],['Əsas menyu','branding-sidebar'],['Setup','branding-setup']]){const card=node('article',undefined,'branding-example '+cls),marker=node('small',title),stage=node('div',undefined,'branding-stage'),image=node('img');image.src='brand.png';image.alt='Şirkət loqosu';const product=node('strong'),company=node('span'),complex=node('p');stage.append(image,product,company,complex);card.append(marker,stage);examples.append(card);brands.push({image,product,company,complex})}
  let logo='brand.png',selection=0
  function update(){for(const b of brands){b.image.src=logo;b.product.textContent=inputs.product.value.trim()||'Proqram adı';b.company.textContent=inputs.company.value.trim()||'Şirkət adı';b.complex.textContent=inputs.complex.value.trim()||'Kompleks adı'}}
  Object.values(inputs).forEach(input=>input.oninput=update)
  file.onchange=()=>{const chosen=file.files?.[0],ticket=++selection;if(!chosen)return;if(!['image/png','image/jpeg','image/webp'].includes(chosen.type)||chosen.size>2*1024*1024){note.textContent='Yalnız 2 MB-a qədər PNG, JPG və WebP seçin.';return}const reader=new FileReader();reader.onload=()=>{if(ticket!==selection||!form.isConnected)return;const pic=new Image();pic.onload=()=>{if(ticket!==selection||!form.isConnected)return;logo=String(reader.result);fileName.textContent=chosen.name;note.textContent='Loqo önizləməyə tətbiq edildi.';update()};pic.onerror=()=>{note.textContent='Şəkil açıla bilmədi.'};pic.src=reader.result};reader.onerror=()=>{note.textContent='Şəkil oxuna bilmədi.'};reader.readAsDataURL(chosen)}
  const actions=node('div',undefined,'report-actions');const reset=node('button','Önizləməni sıfırla','soft'),save=node('button','Yadda saxla · backend mərhələsi','soft');reset.type=save.type='button';save.disabled=true;reset.onclick=()=>{selection++;for(const [key,input] of Object.entries(inputs))input.value=defaults[key];file.value='';fileName.textContent='Fayl seçilməyib';logo='brand.png';note.textContent='Önizləmə ilkin vəziyyətə qaytarıldı.';update()};actions.append(reset,save)
  form.replaceChildren(header,fields,note,node('h3','Canlı görünüş'),examples,actions);update()
 }
 function organizationForm(form,moduleName){
  const isComplex=moduleName==='Komplekslər',heading=node('div',undefined,'report-subheading'),status=node('p','PostgreSQL məlumatları yüklənir…','muted')
  heading.append(node('h3',moduleName),node('p','Yeni qeyd cari təşkilatın PostgreSQL bazasında saxlanılır.'));status.setAttribute('role','status');form.replaceChildren(heading,status)
  const epoch=sessionEpoch
  loadCatalog().then(current=>{
   if(!status.isConnected||epoch!==sessionEpoch||role!=='admin')return
   const fields=node('div',undefined,'preview-form-grid'),inputs={}
   function field(key,title,limit,required,choices){
    const label=node('label',title),input=node(choices?'select':'input')
    if(choices){input.append(new Option('Seçin',''));for(const [v,t] of choices)input.append(new Option(t,v))}
    else{input.type='text';input.maxLength=limit;input.autocomplete='off'}
    input.required=required;inputs[key]=input;label.append(input);fields.append(label);return input
   }
   if(isComplex)field('organizationId','Təşkilat / MTK',36,true,current.organizations.map(org=>[org.id,org.name+' · '+org.code]))
   field('code','Unikal kod',80,true);field('name',isComplex?'Kompleksin adı':'Təşkilatın adı',120,true);field('address','Ünvan',240,false)
   if(isComplex){
    field('construction','Tikinti mərhələsi',32,true,[['planned','Layihələndirmə'],['under_construction','Tikinti'],['completed','Tamamlanıb']]).value='planned'
    field('sales','Satış statusu',32,true,[['not_started','Başlanmayıb'],['selling','Satışda'],['sold','Satılıb']]).value='not_started'
    field('operation','İstismar statusu',32,true,[['not_started','Başlanmayıb'],['active','İstismarda'],['archived','Arxiv']]).value='not_started'
   }else{field('legalName','Hüquqi ad',160,false);field('registrationNumber','VÖEN',40,false)}
   status.textContent=isComplex&&!current.organizations.length?'Əvvəl təşkilat / MTK yaradın.':'Məcburi sahələr: kod və ad'+(isComplex?', təşkilat.':'.')
   const actions=node('div',undefined,'report-actions'),save=node('button','Yadda saxla','soft');save.type='button';save.disabled=isComplex&&!current.organizations.length;actions.append(save);form.replaceChildren(heading,fields,status,actions)
   save.onclick=async()=>{
    if(save.disabled)return
    for(const input of Object.values(inputs))if(!input.reportValidity())return
    const values=Object.fromEntries(Object.entries(inputs).map(([key,input])=>[key,input.value.trim()]))
    save.disabled=true;status.textContent='Saxlanılır…'
    try{
     const result=await call(isComplex?'platformComplexCreate':'platformOrganizationCreate',values)
     if(!result?.id)throw Error('Qeydin yaradılması təsdiqlənmədi.')
     if(epoch!==sessionEpoch)return
     catalog=null
     if(status.isConnected){
      for(const input of Object.values(inputs))if(input.tagName==='INPUT')input.value=''
      status.textContent='Yeni qeyd PostgreSQL bazasında saxlanıldı.'
     }
     try{await loadCatalog()}catch(_){if(status.isConnected)status.textContent='Qeyd saxlanıldı. Reyestri yenidən açaraq məlumatları təzələyin.'}
    }catch(error){if(status.isConnected)status.textContent=String(error)}
    finally{if(status.isConnected)save.disabled=false}
   }
  }).catch(error=>{if(status.isConnected)status.textContent=String(error)})
 }
 function structureForm(form,moduleName){
  const heading=node('div',undefined,'report-subheading'),status=node('p','PostgreSQL strukturu yüklənir…','muted'),modeBar=node('div',undefined,'preview-module-tabs'),contentBox=node('div')
  heading.append(node('h3',moduleName),node('p','Hər kompleks, bina, blok və mərtəbənin strukturu sərbəst yaradılır.'));status.setAttribute('role','status');form.replaceChildren(heading,modeBar,status,contentBox)
  const modes=moduleName==='Binalar və bloklar'?[['building','Bina yarat'],['block','Blok / giriş yarat']]:[['floor','Mərtəbə yarat'],['unit','Əmlak yarat'],['occupancy','Sakinlər və mülkiyyətçilər']]
  const epoch=sessionEpoch;let activeMode=modes[0][0],ticket=0
  async function draw(mode){
   activeMode=mode;const revision=++ticket;status.textContent='Struktur yüklənir…';contentBox.replaceChildren()
   for(const button of modeBar.children){button.classList.toggle('active',button.dataset.mode===mode);button.setAttribute('aria-pressed',String(button.dataset.mode===mode))}
   try{
    const current=await loadCatalog();if(revision!==ticket||!status.isConnected||epoch!==sessionEpoch||role!=='admin')return
    const controls=node('div',undefined,'preview-form-grid'),inputs={},choices=(input,values,preserve=false)=>{
     const selected=preserve?input.value:'';input.replaceChildren(new Option('Seçin',''));for(const [key,text] of values)input.append(new Option(text,key));if([...input.options].some(o=>o.value===selected))input.value=selected
    }
    function field(key,label,{items=null,type='text',required=true,max=120,min=null,step=null}={}){
     const wrapper=node('label',label),input=node(items!==null?'select':'input');if(items!==null)choices(input,items);else{input.type=type;input.maxLength=max;input.autocomplete='off';if(min!==null)input.min=String(min);if(step!==null)input.step=String(step)}
     input.required=required;inputs[key]=input;wrapper.append(input);controls.append(wrapper);return input
    }
    const complex=field('complexId','Kompleks',{items:current.complexes.map(c=>[c.id,c.organization+' · '+c.name+' · '+c.code])})
    let building,block,floor,unit
    if(mode!=='building')building=field('buildingId','Bina',{items:[]})
    if(mode==='floor'||mode==='unit'||mode==='occupancy')block=field('blockId','Blok / giriş',{items:[]})
    if(mode==='unit'||mode==='occupancy')floor=field('floorId','Mərtəbə',{items:[]})
    if(mode==='occupancy')unit=field('unitId','Əmlak',{items:[]})
    function fillUnits(){if(unit){choices(unit,current.properties.filter(p=>p.floorId===floor.value).map(p=>[p.id,p.number+' · '+p.code]))}}
    function fillFloors(){if(floor){choices(floor,current.floors.filter(f=>f.blockId===block.value).map(f=>[f.id,f.label+' · '+f.level]));fillUnits()}}
    function fillBlocks(){if(block){choices(block,current.structure.filter(r=>r.buildingId===building.value&&r.blockId).map(r=>[r.blockId,r.block]));fillFloors()}}
    function fillBuildings(){if(building){const map=new Map(current.structure.filter(r=>r.complexId===complex.value).map(r=>[r.buildingId,r.building]));choices(building,[...map]);fillBlocks()}}
    complex.onchange=fillBuildings;if(building)building.onchange=fillBlocks;if(block)block.onchange=fillFloors;if(floor)floor.onchange=fillUnits
    if(mode==='building'||mode==='block'){field('code','Unikal kod',{max:80});field('name',mode==='building'?'Bina adı':'Blok / giriş adı')}
    if(mode==='floor'){field('level','Mərtəbə nömrəsi',{type:'number',min:-20,step:1}).max='300';field('label','Mərtəbə adı',{max:80});field('kind','Mərtəbə növü',{items:[['residential','Yaşayış'],['commercial','Kommersiya'],['mixed','Qarışıq'],['parking','Avtodayanacaq'],['technical','Texniki'],['other','Digər / zirzəmi']]})}
    if(mode==='unit'){
     field('number','Əmlak nömrəsi',{max:80});field('code','Unikal əmlak kodu (boş = avtomatik)',{max:128,required:false});field('kind','Əmlak növü',{items:[['apartment','Mənzil'],['shop','Mağaza'],['office','Ofis'],['storage','Anbar'],['parking','Avtodayanacaq'],['technical','Texniki sahə'],['other','Digər']]})
     field('area','Sahə (m²)',{type:'number',required:false,min:0,step:.01});field('rooms','Otaq sayı',{type:'number',required:false,min:0,step:1}).max='200'
     field('status','Status',{items:[['available','Boş'],['occupied','Məskunlaşıb'],['sold','Satılıb'],['inactive','Deaktiv']]}).value='available'
    }
    if(mode==='occupancy'){
     field('relationship','Əlaqə növü',{items:[['owner','Mülkiyyətçi'],['resident','Sakin'],['family','Ailə üzvü'],['tenant','Kirayəçi'],['other','Digər']]})
     field('firstName','Ad',{max:100});field('lastName','Soyad',{max:100});field('fatherName','Ata adı',{required:false,max:100});field('phone','Əlaqə nömrəsi',{required:false,max:48});field('email','E-poçt',{type:'email',required:false,max:160})
     field('starts','Başlanğıc tarixi',{type:'date'});field('ends','Bitmə tarixi',{type:'date',required:false})
    }
    const actions=node('div',undefined,'report-actions'),save=node('button','Yadda saxla','soft');save.type='button';actions.append(save);contentBox.append(controls,actions);status.textContent='Məlumat yalnız PostgreSQL bazasında saxlanılır.'
    let occupancyPanel=null,listRevision=0
    async function loadOccupants(){
     if(!occupancyPanel)return
     const selected=unit.value,seq=++listRevision;occupancyPanel.replaceChildren(node('h3','Sakin, ailə və mülkiyyət tarixçəsi'))
     if(!selected){occupancyPanel.append(node('p','Əvvəl əmlakı seçin.','muted'));return}
     try{
      const records=await call('platformOccupancyList',{unitId:selected});if(!occupancyPanel.isConnected||seq!==listRevision||epoch!==sessionEpoch)return
      if(!Array.isArray(records))throw Error('Tarixçə yüklənmədi.')
      const wrap=node('div',undefined,'report-table'),table=node('table'),thead=node('thead'),headerRow=node('tr'),body=node('tbody')
      for(const text of ['Şəxs','Əlaqə','Başlanğıc','Bitmə','Əməliyyat'])headerRow.append(node('th',text));thead.append(headerRow);table.append(thead,body)
      const names={owner:'Mülkiyyətçi',resident:'Sakin',family:'Ailə üzvü',tenant:'Kirayəçi',other:'Digər'}
      for(const row of records){
       const tr=node('tr');for(const text of [row.display,names[row.relationship]||row.relationship,row.starts||'Məlum deyil',row.ends||'Aktiv'])tr.append(node('td',text))
       const cell=node('td')
       if(!row.ends){
        const date=node('input');date.type='date';date.setAttribute('aria-label','Əlaqənin bitmə tarixi')
        const end=node('button','Əlaqəni bitir','soft');end.type='button';end.onclick=async()=>{
         if(!date.value||!date.reportValidity()||end.disabled)return
         end.disabled=true
         try{const result=await call('platformOccupancyEnd',{unitId:selected,id:row.id,ends:date.value});if(!result?.id)throw Error('Əlaqənin bitməsi təsdiqlənmədi.');if(epoch===sessionEpoch&&unit.value===selected)await loadOccupants()}catch(error){if(status.isConnected)status.textContent=String(error)}finally{if(end.isConnected)end.disabled=false}
        };cell.append(date,end)
       }else cell.textContent='Tarixçə'
       tr.append(cell);body.append(tr)
      }
      if(records.length)wrap.append(table);else wrap.append(node('p','Bu əmlak üçün əlaqə hələ qeyd edilməyib.'))
      occupancyPanel.append(wrap)
     }catch(error){if(occupancyPanel.isConnected&&seq===listRevision)occupancyPanel.append(node('p',String(error),'error'))}
    }
    if(mode==='occupancy'){
     occupancyPanel=node('article',undefined,'report-panel');contentBox.append(occupancyPanel)
     for(const [input,handler] of [[complex,fillBuildings],[building,fillBlocks],[block,fillFloors],[floor,fillUnits]])input.onchange=()=>{handler();void loadOccupants()}
     unit.onchange=()=>loadOccupants();void loadOccupants()
    }
    save.onclick=async()=>{
     if(save.disabled)return;for(const input of Object.values(inputs))if(!input.reportValidity())return
     const values=Object.fromEntries(Object.entries(inputs).map(([key,input])=>[key,input.value.trim()]))
     if(mode==='floor')values.level=Number(values.level)
     if(mode==='unit')values.rooms=values.rooms===''?null:Number(values.rooms)
     const operation={building:'platformBuildingCreate',block:'platformBlockCreate',floor:'platformFloorCreate',unit:'platformUnitCreate',occupancy:'platformOccupancyCreate'}[mode]
     save.disabled=true;status.textContent='Saxlanılır…'
     try{
      const result=await call(operation,values);if(!result?.id)throw Error('Qeydin yaradılması təsdiqlənmədi.')
      if(epoch!==sessionEpoch)return;catalog=null
      if(revision!==ticket||!status.isConnected)return
      for(const input of Object.values(inputs))if(input.tagName==='INPUT')input.value=''
      status.textContent='Yeni qeyd PostgreSQL bazasında saxlanıldı.'+(result.code?' Kod: '+String(result.code):'')
      if(mode==='occupancy')await loadOccupants()
     }catch(error){if(revision===ticket&&status.isConnected)status.textContent=String(error)}
     finally{if(revision===ticket&&status.isConnected)save.disabled=false}
    }
   }catch(error){if(revision===ticket&&status.isConnected)status.textContent=String(error)}
  }
  for(const [mode,label] of modes){const b=node('button',label,'soft');b.type='button';b.dataset.mode=mode;b.onclick=()=>draw(mode);modeBar.append(b)};void draw(activeMode)
 }
 function codeTemplateForm(form){
  const heading=node('div',undefined,'report-subheading'),status=node('p','Kompleks məlumatları yüklənir…','muted')
  heading.append(node('h3','Kodlaşdırma qaydaları'),node('p','Yeni əmlak kodları bu kompleksin qaydasına əsasən yaradılır. Mövcud kodlar dəyişmir.'));status.setAttribute('role','status');form.replaceChildren(heading,status)
  const epoch=sessionEpoch
  loadCatalog().then(current=>{
   if(!status.isConnected||epoch!==sessionEpoch)return
   const fields=node('div',undefined,'preview-form-grid'),complex=node('select'),template=node('input'),prefix=node('input'),separator=node('select'),order=node('select'),width=node('select'),preview=node('p','Nümunə kod: —','muted')
   complex.required=true;complex.append(new Option('Kompleksi seçin',''));for(const c of current.complexes)complex.append(new Option(c.organization+' · '+c.name+' · '+c.code,c.id))
   template.maxLength=128;template.required=true;template.placeholder='{entrance}-{floor:2}-{unit:2}';prefix.maxLength=40
   for(const sep of ['-','/','.',''])separator.append(new Option(sep||'Ayırıcı yoxdur',sep))
   for(const [value,label] of [['entrance,floor,unit','Blok · mərtəbə · mənzil'],['building,entrance,floor,unit','Bina · blok · mərtəbə · mənzil'],['complex,building,entrance,floor,unit','Kompleks · bina · blok · mərtəbə · mənzil'],['floor,unit','Mərtəbə · mənzil']])order.append(new Option(label,value))
   for(let n=1;n<=6;n++)width.append(new Option(String(n),String(n)));width.value='2'
   const label=(text,input)=>{const wrapper=node('label',text);wrapper.append(input);fields.append(wrapper)}
   label('Kompleks',complex);label('Kod prefiksi (istəyə görə)',prefix);label('Ayırıcı',separator);label('Kod sırası',order);label('Rəqəm uzunluğu',width);label('Kod şablonu',template)
   function show(){let value=template.value;const samples={complex:'CMP',building:'B1',entrance:'A',floor:'2',unit:'1'};preview.textContent='Nümunə kod: '+value.replace(/\{(complex|building|entrance|floor|unit)(?::([1-6]))?\}/g,(_,k,n)=>n?samples[k].padStart(Number(n),'0'):samples[k])}
   function generate(){const sep=separator.value;template.value=[...(prefix.value.trim()?[prefix.value.trim()]:[]),...order.value.split(',').map(key=>'{'+key+(['floor','unit'].includes(key)?':'+width.value:'')+'}')].join(sep);show()}
   for(const input of [prefix,separator,order,width])input.onchange=generate
   template.oninput=show;complex.onchange=()=>{template.value=current.complexes.find(c=>c.id===complex.value)?.codeTemplate||'';show()}
   const actions=node('div',undefined,'report-actions'),save=node('button','Qaydanı yadda saxla','soft');save.type='button';actions.append(save);form.replaceChildren(heading,fields,preview,status,actions);status.textContent='Kompleksi seçin və kod qaydasını təyin edin.'
   save.onclick=async()=>{if(save.disabled||!complex.reportValidity()||!template.reportValidity())return;save.disabled=true;status.textContent='Saxlanılır…';try{const r=await call('platformCodeTemplateSave',{complexId:complex.value,template:template.value.trim()});if(!r?.id)throw Error('Qayda təsdiqlənmədi.');if(epoch!==sessionEpoch)return;catalog=null;if(status.isConnected){status.textContent='Kodlaşdırma qaydası saxlanıldı.';preview.textContent='Nümunə kod: '+String(r.example)}}catch(error){if(status.isConnected)status.textContent=String(error)}finally{if(status.isConnected)save.disabled=false}}
  }).catch(error=>{if(status.isConnected)status.textContent=String(error)})
 }
 function financePlatformForm(form,moduleName){
  const compare=moduleName==='Müqayisəli hesabat',heading=node('div',undefined,'report-subheading'),status=node('p','Komplekslər yüklənir…','muted')
  heading.append(node('h3',moduleName),node('p',compare?'Eyni təşkilat daxilində iki kompleksin göstəricilərini müqayisə edin.':'Tarif seçilmiş kompleksin uyğun əmlaklarına atomik tətbiq edilir. Əvvəl məbləği yoxlayın.'));status.setAttribute('role','status');form.replaceChildren(heading,status)
  const epoch=sessionEpoch
  loadCatalog().then(catalog=>{
   if(!status.isConnected||epoch!==sessionEpoch)return
   const fields=node('div',undefined,'preview-form-grid'),inputs={},results=node('article',undefined,'report-panel')
   const complexes=catalog.complexes.map(c=>[c.id,c.organization+' · '+c.name+' · '+c.code])
   function field(key,label,{items=null,type='text',required=true,max=200}={}){
    const wrap=node('label',label),input=node(items!==null?'select':'input');if(items!==null){if(required)input.append(new Option('Seçin',''));for(const [v,t] of items)input.append(new Option(t,v))}else{input.type=type;input.maxLength=max;input.autocomplete='off'}
    input.required=required;inputs[key]=input;wrap.append(input);fields.append(wrap);return input
   }
   if(compare){field('firstComplexId','Birinci kompleks',{items:complexes});field('secondComplexId','İkinci kompleks',{items:complexes});field('from','Başlanğıc tarixi',{type:'date'});field('to','Son tarix',{type:'date'})}
   else{
    field('complexId','Kompleks',{items:complexes});field('title','Xidmətin adı');field('method','Hesablanma üsulu',{items:[['fixed','Sabit məbləğ'],['area','Sahəyə görə (AZN/m²)']]}).value='fixed'
    field('kind','Əmlak kateqoriyası',{required:false,items:[['','Bütün əmlaklar'],['apartment','Mənzil'],['shop','Mağaza'],['office','Ofis'],['storage','Anbar'],['parking','Avtodayanacaq'],['technical','Texniki sahə'],['other','Digər']]})
    const amount=field('amount','Tarif (AZN)',{type:'number'});amount.min='0.01';amount.step='0.01'
    field('start','Qüvvəyə minmə ayı',{type:'month'});field('finish','Bitmə ayı (istəyə görə)',{type:'month',required:false})
   }
   let preview=null,revision=0
   const actions=node('div',undefined,'report-actions'),check=node('button',compare?'Müqayisə et':'Tarifi yoxla','soft'),save=node('button','Təsdiq et və yadda saxla','soft');check.type=save.type='button';save.disabled=true;actions.append(check);if(!compare)actions.append(save)
   function invalidate(){revision++;preview=null;save.disabled=true;results.replaceChildren();status.textContent='Məlumatları seçin.'}for(const input of Object.values(inputs))input.oninput=invalidate
   function payload(){for(const input of Object.values(inputs))if(!input.reportValidity())return null;const v=Object.fromEntries(Object.entries(inputs).map(([key,input])=>[key,input.value.trim()]));if(!compare){const m=/^(\d+)(?:\.(\d{1,2}))?$/.exec(v.amount);if(!m){status.textContent='Məbləği iki qəpik rəqəminə qədər daxil edin.';return null}const cents=Number(m[1])*100+Number((m[2]||'').padEnd(2,'0'));if(!Number.isSafeInteger(cents)||cents<1){status.textContent='Tarif məbləği düzgün deyil.';return null}v.amount=cents}return v}
   const money=cents=>(Number(cents)/100).toLocaleString('az-AZ',{minimumFractionDigits:2,maximumFractionDigits:2})+' ₼'
   function renderComparison(data){
    const table=node('table'),head=node('thead'),hr=node('tr'),body=node('tbody'),wrap=node('div',undefined,'report-table')
    for(const key of ['Kompleks','Əmlak sayı','Cihaz sayı','Dövrün ödənişi','Dövrün fakturası','Cari borc (bütün tarixçə)'])hr.append(node('th',key));head.append(hr);table.append(head,body)
    for(const c of data.complexes||[]){const row=node('tr');for(const val of [c.name,c.units,c.devices,money(c.paymentsCents),money(c.billedCents),money(c.currentDebtCents)])row.append(node('td',String(val)));body.append(row)}wrap.append(table);results.replaceChildren(wrap)
   }
   check.onclick=async()=>{if(check.disabled)return;const v=payload();if(!v)return;const rev=++revision;check.disabled=true;save.disabled=true;preview=null;status.textContent='Hesablanır…';try{const r=await call(compare?'platformCompare':'platformTariffPreview',v);if(rev!==revision||epoch!==sessionEpoch||!status.isConnected)return;if(compare){renderComparison(r);status.textContent='Müqayisə hazırdır.'}else{preview={v,r};results.replaceChildren(node('h3','Tarif önizləməsi'),node('p','Əmlak sayı: '+String(r.count)+' · Aylıq cəmi: '+money(r.totalCents)),node('p','Uyğun olmayan: '+String(r.invalid)+' · Üst-üstə düşən: '+String(r.conflicts)));save.disabled=Number(r.invalid)!==0||Number(r.conflicts)!==0;status.textContent=save.disabled?'Əvvəl uyğunsuzluqları aradan qaldırın.':'Nəticəni yoxlayıb təsdiq edin.'}}catch(error){if(status.isConnected&&rev===revision)status.textContent=String(error)}finally{if(status.isConnected)check.disabled=false}}
   save.onclick=async()=>{if(save.disabled||!preview)return;const p=preview;save.disabled=true;check.disabled=true;status.textContent='Tarif saxlanılır…';try{const r=await call('platformTariffCreate',{...p.v,confirm:true,expectedCount:p.r.count,expectedTotal:p.r.totalCents});if(r?.saved!==true)throw Error('Saxlama təsdiqlənmədi.');if(status.isConnected){status.textContent='Tarif '+r.count+' əmlak üçün PostgreSQL-də saxlanıldı.';preview=null}}catch(error){if(status.isConnected)status.textContent=String(error);preview=null}finally{if(status.isConnected)check.disabled=false}}
   form.replaceChildren(heading,fields,status,actions,results)
   status.textContent=compare?'İki fərqli kompleksi və tarix aralığını seçin.':'Sabit və sahəyə görə tariflər aktivdir. Sayğac əsaslı hesablama ayrıca ölçü məlumatları tələb edir.'
  }).catch(error=>{if(status.isConnected)status.textContent=String(error)})
 }
 function choose(index){
  selectMenu(index+1);const [title,note,modules]=previewSections[index],head=node('div',undefined,'report-subheading')
  head.append(node('h3',title),node('p',note))
  const tabs=node('div',undefined,'preview-module-tabs'),form=node('article',undefined,'report-panel')
  const complexes=[...hierarchy.keys()],buildingsList=[...new Set(units.map(r=>String(r[3]||'')).filter(Boolean))],blocks=[...new Set(units.map(r=>String(r[4]||'')).filter(Boolean))]
  const opt=(label,values)=>[label,'select',values],txt=(label,placeholder='')=>[label,'text',placeholder],num=(label,min=0)=>[label,'number',min],date=label=>[label,'date'],amount=label=>[label,'number',0],choice=(label,...values)=>opt(label,values)
  const complex=()=>opt('Kompleks',complexes),building=()=>opt('Bina',buildingsList),block=()=>opt('Blok',blocks)
  const schemas={
   'Holdinqlər':[txt('Holdinqin adı'),txt('VÖEN'),txt('Rəsmi sayt'),txt('Əlaqə nömrəsi'),choice('Status','Aktiv','Deaktiv')],
   'Təşkilatlar / MTK':[txt('Holdinq'),txt('Təşkilatın hüquqi adı'),choice('Təşkilat növü','MMC','MTK','Fərdi idarəetmə','Digər'),txt('VÖEN'),txt('Məsul şəxs'),choice('Status','Aktiv','Deaktiv')],
   'Komplekslər':[txt('Təşkilat'),txt('Kompleksin adı'),txt('Ünvan'),choice('Mərhələ','Layihələndirmə','Tikinti','İstismar','Arxiv'),date('İstismara verilmə tarixi'),txt('Məsul şəxs')],
   'Binalar və bloklar':[complex(),txt('Bina adı / nömrəsi'),txt('Blok adı / nömrəsi'),num('Mərtəbə sayı',1),num('Yeraltı mərtəbə sayı'),choice('Bina statusu','Tikinti','İstismar','Təmir')],
   'Mərtəbələr və əmlak':[complex(),building(),block(),num('Mərtəbə nömrəsi',-5),choice('Əmlak növü','Yaşayış','Qeyri-yaşayış','Avtopark','Texniki sahə'),num('Əmlak sayı'),amount('Sahə (m²)')],
   'Kodlaşdırma qaydaları':[complex(),txt('Kod prefiksi','Məsələn, A'),choice('Ayırıcı','-', '/', '.', 'Ayırıcı yoxdur'),choice('Kod sırası','Bina · blok · mərtəbə · mənzil','Blok · mərtəbə · mənzil','Mərtəbə · mənzil'),num('Nömrə uzunluğu',1),txt('Nümunə kod','A-02-01')],
   'Tarif və xidmətlər':[complex(),txt('Xidmətin adı'),choice('Hesablanma üsulu','Sabit məbləğ','Sahəyə görə','Sayğaca görə'),amount('Tarif (AZN)'),date('Qüvvəyə minmə tarixi'),date('Bitmə tarixi')],
   'Müqayisəli hesabat':[opt('Birinci kompleks',complexes),opt('İkinci kompleks',complexes),date('Başlanğıc tarixi'),date('Bitmə tarixi'),choice('Göstərici','Mədaxil','Fakturalar','Borc','Əmlak sayı','Cihazlar')],
   'Xərclər və planlama':[complex(),txt('Xərc kateqoriyası'),txt('Məsul şəxs'),amount('Planlaşdırılan büdcə (AZN)'),amount('Faktiki xərc (AZN)'),date('Tarix')],
   'Avadanlıq reyestri':[complex(),building(),block(),choice('Cihaz növü','Giriş paneli','RFID oxuyucu','Lift','Kamera','Şəbəkə avadanlığı','Digər'),txt('Model'),txt('Yerləşmə'),txt('Şəbəkə ünvanı'),choice('Vəziyyət','Aktiv','Deaktiv','Nasaz')],
   'Giriş nəzarəti':[complex(),block(),txt('Giriş nöqtəsi'),choice('Kart kateqoriyası','Sakin','Əməkdaş','Administrator','Qonaq'),choice('İcazə','Yalnız seçilmiş blok','Təyin edilmiş girişlər')],
   'Texniki xidmət':[complex(),txt('Avadanlıq'),date('Servis tarixi'),txt('Məsul şəxs'),choice('Prioritet','Aşağı','Orta','Yüksək','Kritik'),choice('Status','Planlaşdırılıb','İcradadır','Tamamlanıb')],
   'İstifadəçilər və rollar':[txt('Təşkilat'),complex(),txt('İstifadəçi adı'),choice('Rol','Administrator','Nəzarətçi','Mühasib','RFID operatoru','Auditor','İstifadəçi'),choice('Hesab statusu','Aktiv','Deaktiv','Bloklanmış')],
   'Server və ehtiyat nüsxə':[choice('Rejim','Mərkəzi server','İşçi stansiyası'),txt('Server ünvanı'),num('PostgreSQL portu',1),txt('Baza adı'),choice('Ehtiyat nüsxə dövrü','Gündəlik','Həftəlik','Əl ilə')],
   'Lisenziya idarəetməsi':[txt('Müştəri / təşkilat'),choice('Plan','Aylıq','İllik'),date('Başlanğıc'),date('Bitmə'),num('İcazəli kompleks sayı',1),num('İcazəli istifadəçi sayı',1),choice('Lisenziya statusu','Aktiv','Gözləyir','Müddəti bitib')]
  }
  function fieldView(module,i){
   for(const [j,b] of [...tabs.children].entries()){b.classList.toggle('active',i===j);b.setAttribute('aria-pressed',String(i===j))}
   const [name,fields]=module;if(name==='Brend və ilkin konfiqurasiya'){brandingForm(form);return}if(name==='Təşkilatlar / MTK'||name==='Komplekslər'){organizationForm(form,name);return}if(name==='Binalar və bloklar'||name==='Mərtəbələr və əmlak'){structureForm(form,name);return}if(name==='Kodlaşdırma qaydaları'){codeTemplateForm(form);return}if(name==='Tarif və xidmətlər'||name==='Müqayisəli hesabat'){financePlatformForm(form,name);return}
   const heading=node('div',undefined,'report-subheading');heading.append(node('h3',name),node('p','Vizual forma · məlumat bazasına yazılmır'))
   const controls=node('div',undefined,'preview-form-grid')
   for(const [field,type,options] of schemas[name]||fields.split(' · ').map(f=>txt(f))){
    const label=node('label',field),input=node(type==='select'?'select':'input')
    if(type==='select'){const empty=node('option','Seçin');empty.value='';input.append(empty);for(const value of options){const option=node('option',value);option.value=value;input.append(option)}}
    else{input.type=type;if(type==='number'){input.min=options;input.step=field.includes('AZN')||field.includes('m²')?'0.01':'1'}else if(type==='text'){input.placeholder=options||field;input.maxLength=120}input.autocomplete='off'}
    label.append(input);controls.append(label)
   }
   const actions=node('div',undefined,'report-actions'),reset=node('button','Təmizlə','soft'),save=node('button','Yadda saxla · hələ aktiv deyil','soft')
   reset.type=save.type='button';reset.onclick=()=>{for(const input of controls.querySelectorAll('input,select'))input.value=''};save.disabled=true;actions.append(reset,save);form.replaceChildren(heading,controls,actions)
  }
  modules.forEach((m,i)=>{const button=node('button',m[0],'soft');button.type='button';button.onclick=()=>fieldView(m,i);tabs.append(button)});content.replaceChildren(head,tabs,form);fieldView(modules[0],0)
 }

 const list=node('button','Komplekslər reyestri','soft');list.type='button';list.onclick=directory;menu.append(list)
 previewSections.forEach(([title],i)=>{const b=node('button',title,'soft');b.type='button';b.onclick=()=>choose(i);menu.append(b)});directory()
 loadCatalog().then(()=>{if(root.isConnected&&content.dataset.category==='1')directory()}).catch(()=>{if(root.isConnected&&content.dataset.category==='1')content.prepend(node('p','PostgreSQL kompleks reyestri yüklənmədi. Mövcud məlumatlar göstərilir.','error'))})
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
function localScopePage(){return ['u','b','p','t','d','r'].includes(tab)&&!(available(tab).length&&!local)}
function resetLocalScope(){localScope.complex=localScope.building=localScope.block=''}
function scopeLabel(){return [localScope.complex,localScope.building,localScope.block].filter(Boolean).join(' / ')}
function localScopeControls(){const all=data.u||[],complexes=reporting.scopeValues(all,2),buildings=reporting.scopeValues(reporting.scopeUnits(all,{complex:localScope.complex}),3),blocks=reporting.scopeValues(reporting.scopeUnits(all,{complex:localScope.complex,building:localScope.building}),4);return '<div class="local-scope-controls">'+[['scopeComplex','Kompleks','Bütün komplekslər',complexes,localScope.complex],['scopeBuilding','Bina','Bütün binalar',buildings,localScope.building],['scopeBlock','Blok','Bütün bloklar',blocks,localScope.block]].map(([id,title,empty,values,v])=>'<label>'+title+'<select id="'+id+'"><option value="">'+empty+'</option>'+opts(values,v)+'</select></label>').join('')+'</div>'}
function monthFilters(archived){
 const modes=available('r').length?btn('ledger',local?'Portal tarixçəsinə bax':'Yerli uçota keç','','soft'):''
 const blocks=archived?'<label>Arxiv üzrə blok<select id="block" aria-label="Blok"><option value="">Bütün bloklar</option>'+opts([...new Set(data.u.map(x=>x[4]))],block)+'</select></label>':localScopeControls()
 const views=archived?available('r').map(x=>btn('kindTab',x==='Mədaxil'?'Əməliyyatlar':x,x,x===kind?'':'soft')).join(''):''
 return '<div class="month-toolbar"><div class="month-toolbar-main"><div class="month-tabs">'+modes+views+'</div><div class="month-export">'+(archived?(can('export')||grants.some(k=>k.endsWith('.export'))?btn('xlsx','Excel'):''):(can('export')?(localScope.complex||localScope.building?'<button type="button" disabled title="Kompleks və bina üzrə ixrac növbəti mərhələdə qoşulacaq">Excel · kompleks/bina ixracı hazır deyil</button>':btn('export','Excel • hesabat')):'')+(can('backup')?btn('backup','Arxivlə'):''))+'</div></div><div class="month-toolbar-filter"><div class="month-scope">'+blocks+'</div><div class="month-period">'+azDateField('from','Başlanğıc',from,'date',false,true)+azDateField('to','Son tarix',to,'date',false,true)+'</div><div class="month-presets">'+btn('monthRange','Bu ay','current','soft')+btn('monthRange','Keçən ay','previous','soft')+(archived?btn('monthRange','Arxiv ayı','archive','soft'):'')+btn('clearFilters','Sıfırla','','soft')+'</div>'+ (archived?'<div class="month-search-tools"><input id="search" placeholder="Mənzil ID, ev kodu və ya ad…" value="">'+(linked(kind)?btn('missing',onlyMissing?'Hamısını göstər':'Əlaqəsiz'):'')+'</div>':'')+'</div></div>'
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
const localScope={complex:'',building:'',block:''};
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
const labels={platform:'Komplekslər',quality:'Məlumat keyfiyyəti',integrations:'RFID və inteqrasiya',support:'Sistem və dəstək',db:'Baza və ehtiyat nüsxə',rc:'Kart qeydiyyatı',z:'Sakinlər və hesablar',rf:'RFID kartları',infra:'İnfrastruktur',o:'İcmal',u:'Yerli mənzillər',t:'Xidmətlər',b:'Fakturalar',p:'Ödənişlər',d:'Borclar',r:'Ay sonu',h:'Audit',sec:'Təhlükəsizlik',a:'Ayarlar',about:'Proqram haqqında'}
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
function notify(e){if(role)headerUi.record(e);let el=document.createElement('div');el.className='toast';el.textContent=e;document.body.append(el);el.onclick=()=>el.remove();setTimeout(()=>el.remove(),8000)}
let authFirst=false,authMode='login',authPreset=null,authPrevious='',authRemember=false,signingOut=false,sessionEpoch=0;
function paintAuth(){
 main.dataset.page='auth';main.removeAttribute('data-table-workspace');main.removeAttribute('data-printing');
 main.innerHTML=authUi.render(authFirst,authMode,isolated,Boolean(authPrevious));
 const form=main.querySelector('form'),saved=localStorage.getItem('rahat.rememberName');authUi.bindCode(form);
 if(!authFirst&&authMode==='login'){const candidate=authPreset===null?saved:authPreset;if(candidate){form.elements.name.value=candidate;form.elements.rememberName.checked=authRemember||candidate===saved||headerUi.accounts(localStorage).includes(candidate)}}
}
async function login(){
 headerUi.reset();resetLocalScope();document.querySelectorAll('.toast').forEach(n=>n.remove());authPreset=null;authPrevious='';authRemember=false;
 isolated=await call('isolated');authFirst=await call('status');authMode='login'
 if(!authFirst){const saved=await call('resume');if(saved){name=saved.name;role=saved.role;grants=await call('me');applyTablePreferences();tab=visible('o')?'o':visible('u')?'u':'z';local=false;await refresh();return}}
 paintAuth()
}
async function openMyProfile(){
 if(!role)return
 const epoch=sessionEpoch;const person=await call('profileInfo');if(epoch!==sessionEpoch||!role)return;myProfile=person
 const complexes=[...new Set((data.u||[]).map(r=>String(r[2]||'')).filter(Boolean))],buildings=[...new Set((data.u||[]).map(r=>String(r[3]||'')).filter(Boolean))]
 form('profileSave','Mənim profilim',settingsCenter.profileFields(person,role==='admin',{complexes,buildings,lastLoginLabel:person.lastLogin?azDate.timestamp(person.lastLogin):'Məlumat yoxdur'})+'<div class="actions profile-security-actions">'+btn('change','Şifrəni dəyiş','','soft')+btn('logout','Çıxış','','soft')+'</div>')
 settingsCenter.bindAvatar(dlg.querySelector('form'),person);settingsCenter.bindProfileTabs(dlg.querySelector('form'))
}
function openAccountSwitch(preset='',mode='switch'){
 if(!role||signingOut)return
 const title=mode==='add'?'Hesab əlavə et':'Hesab dəyiş'
 const remembered=headerUi.accounts(localStorage).filter(account=>account!==name)
 const description='<p>Cari hesab: <strong>'+esc(name)+'</strong></p><p>Başqa hesaba keçid yalnız təsdiqdən sonra cari sessiyanı bağlayır. Şifrə saxlanmır.</p>'
 if(mode==='switch'&&!preset){
  form('accountSwitch',title,description+(remembered.length?'<label>Yadda saxlanmış hesab<select name="name" required>'+opts(remembered,'')+'</select></label>':'<p>Yadda saxlanmış başqa hesab yoxdur. Əlavə etmək üçün aşağıdakı düyməni seçin.</p>'),'Davam et')
  if(!remembered.length)dlg.querySelector('footer button').hidden=true
  const add=document.createElement('button');add.type='button';add.className='soft';add.textContent='Hesab əlavə et';add.onclick=()=>{dlg.close();openAccountSwitch('','add')};dlg.querySelector('footer').prepend(add)
 }else{
  form('accountSwitch',title,description+'<p>'+(mode==='add'?'Digər mövcud hesabınızla daxil olun və istifadəçi adını yadda saxlayın.':'Seçilmiş hesabla daxil olmaq üçün davam edin.')+'</p>'+(mode==='switch'&&preset?'<label>Seçilmiş hesab<input name="name" value="'+esc(preset)+'" readonly required></label>':field('name','text',preset,true))+(mode==='add'?'<input type="hidden" name="remember" value="yes">':''),'Davam et')
 }
 const cancel=document.createElement('button');cancel.type='button';cancel.className='soft';cancel.textContent='← Geri qayıt';cancel.onclick=()=>dlg.close();dlg.querySelector('footer').prepend(cancel)
}
async function leaveAccount(preset,remember=false){
 if(signingOut||!role)return
 signingOut=true
 try{
  const previous=name;await call('logout');authPrevious=preset===null?'':previous;authRemember=remember
  sessionEpoch++;fillGeneration++;resetLocalScope();clearTimeout(timer);myProfile=null;back='';if(dlg.open)dlg.close()
  document.querySelectorAll('dialog.inspector').forEach(p=>{p.close();p.remove()});document.querySelectorAll('.toast').forEach(n=>n.remove());headerUi.reset()
  snap=null;grants=[];staff=[];lastConflict='';data={};pending=[];sheet=null;role=name=search=block=filter=focus='';tab='o';page=0;kind='Fakturalar';onlyMissing=false;from=mo+'-01';to=today;af=at=auditCategory=securityEvent='';securityPanel='accounts';authFirst=false;authMode='login';authPreset=preset;paintAuth()
 }finally{signingOut=false}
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
async function refresh(){const epoch=sessionEpoch;const next=await call('list');if(epoch!==sessionEpoch||signingOut||!role)return;data=next;if(!myProfile&&role){const person=await call('profileInfo');if(epoch!==sessionEpoch||signingOut||!role)return;myProfile=person}if(snap===null){const archive=await call('snapshot');if(epoch!==sessionEpoch||signingOut||!role)return;snap=archive}render();tick();void checkBackupAuto()}
function profileData(v,r,b){
 const p=data.p.filter(x=>x[2]===v),t=data.t.filter(x=>x[1]===v)
 return '<details><summary>Mənzil və əlaqə məlumatları</summary><dl class="fields">'+keys.map((k,i)=>'<dt>'+esc(k)+'</dt><dd>'+esc(r[i]||'—')+'</dd>').join('')+'</dl></details>'+
 (b.length||p.length||t.length?'<details><summary>Yerli uçot • '+b.length+' faktura, '+p.length+' ödəniş</summary>'+(t.length?table('t',t):'')+(b.length?table('b',b):'')+(p.length?table('p',p):'')+'</details>':'<p>Yeni yerli əməliyyat yoxdur.</p>')
}
let aboutMeta=null,aboutError='',aboutLoading=false
function hydrateWorkspaceFooter(){const version=main.querySelector('[data-workspace-version]'),product=main.querySelector('[data-workspace-product]');if(version){const v=String(aboutMeta?.version||'');version.textContent=/^\d+\.\d+\.\d+(?:\.\d+)?$/.test(v)?'Versiya '+v:''}if(product){const db=String(aboutMeta?.database||'');product.textContent='Rahat İdarə'+(db.toLocaleLowerCase('az').includes('postgresql')?' · PostgreSQL':'')}if(!aboutMeta&&!aboutError&&!aboutLoading&&role)void loadAbout()}
async function loadAbout(){
 if(aboutLoading)return;aboutLoading=true;aboutError='';
 try{aboutMeta=await window.__TAURI__.core.invoke('product_metadata');if(!aboutMeta)aboutError='Məhsul məlumatları oxuna bilmədi.'}catch(e){aboutError='Məhsul məlumatları oxuna bilmədi. Yenidən yoxlayın.'}
 finally{aboutLoading=false;const footerVersion=main.querySelector('[data-workspace-version]');if(footerVersion&&aboutMeta)hydrateWorkspaceFooter();const view=document.getElementById('productAbout');if(view)productAbout.mount(view,aboutMeta&&{...aboutMeta,session_user:myProfile?.display||name,session_login:myProfile?.lastLogin?azDate.timestamp(myProfile.lastLogin):'Məlumat yoxdur'},aboutError)}
}
function render(){
 if(!role)return;
 main.dataset.page=tab;main.toggleAttribute('data-printing',printing);main.toggleAttribute('data-table-workspace',financeUi.isTableWorkspace(tab))
 if(!printing&&(financeUi.isFinancial(tab)||tab==="r")&&size>200){size=200;page=0}
 let admin=role==='admin',scope=localScopePage()?localScope:{block},scoped=Boolean(scope.complex||scope.building||scope.block),units=reporting.scopeUnits(data.u,scope),ids=new Set(units.map(r=>String(r[0]))),bs=data.b.filter(r=>!scoped||ids.has(String(r[1]))),ps=data.p.filter(r=>!scoped||ids.has(String(r[2]))),ts=data.t.filter(r=>!scoped||ids.has(String(r[1]))),inRange=d=>d>=from&&d<=to,p=ps.filter(r=>inRange(r[4])&&r[5]==='Aktiv'),b=bs.filter(r=>inRange(r[4]))
 let html='<aside><div class="sidebar-brand">'+brand+'<div class="sidebar-brand-copy"><strong>Rahat İdarə</strong><span>CAHAN İNŞAAT</span></div></div><button type="button" class="sidebar-toggle" data-a="sidebarToggle" aria-expanded="true" title="Menyunu yığ" aria-label="Menyunu yığ"><svg class="nav-icon" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.65"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M9 5v14 M14 10l-2 2 2 2"/></svg><span>Menyunu yığ</span></button><div class="sidebar-navigation" role="navigation" aria-label="Əsas menyu">'+sideMenu()+'</div><div class="sidebar-footer"><span class="connection-dot"></span><span>Rahat İdarə</span></div></aside><section><header><div class="workspace-heading"><span class="workspace-context"></span><div class="workspace-title-line"><b>'+labels[tab]+'</b><span class="workspace-mode"></span></div></div>'+btn('profile','','','soft')+(!['about','platform'].includes(tab)&&can('export')?'<button type="button" data-a="print" aria-label="PDF / Çap"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="M6 8V3h12v5M6 17H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2M6 14h12v7H6zM18 11h1"/></svg><span>PDF / Çap</span></button>':'')+'</header><h2 class="print">Rahat İdarə • '+labels[tab]+' '+'<span data-print-block></span>'+'</h2><nav>'
 if(localScopePage()&&tab!=='r')html+=localScopeControls();else if(!['a','about','platform','h','sec','db','quality','integrations','support','z','infra','rf','r'].includes(tab)&&tab!=='o'&&!(tab==='t'&&available('t').length&&!local))html+='<label>Arxiv üzrə blok<select id="block"><option value="">Bütün bloklar</option>'+opts([...new Set(data.u.map(x=>x[4]))],block)+'</select></label>'
 let archive=available(tab).length&&(!local||['z','infra','rf'].includes(tab))
 if(['sec','db','quality','integrations','support'].includes(tab))html+='<div class="settings-subnav" role="navigation" aria-label="Ayarlar">'+btn('nav','← Ayarlara qayıt','a','soft')+'</div>';
 if(tab==='rf'&&admin)html+=btn('rfidCaptureOpen','Yerli jurnal oxunuşu')+(snap?btn('source','V5 Excel reyestrini seç'):'')
 if(available(tab).length&&['b','p','d','t'].includes(tab))html+=btn('ledger',local?'Portal tarixçəsinə bax':'Yerli uçota keç')
 if(tab==='rc'&&admin){html+='</nav><div id="rfidRegistration"></div>'}else if(['quality','integrations','support'].includes(tab)){
 html+='</nav><div id="operationsCenter" aria-live="polite">Yüklənir…</div>';queueMicrotask(loadOperationsCenter)
 }else if(tab==='db'){
 html+='</nav><div id="backupCenter" aria-live="polite">Yüklənir…</div>';queueMicrotask(loadBackupCenter)
 }else if(tab==='sec'){
 if(role!=='admin')securityPanel='history'
 html+='<div class="security-nav">'+(role==='admin'?btn('securityPanel','Hesablar və sessiyalar','accounts',securityPanel==='accounts'?'active':'soft'):'')+btn('securityPanel','Giriş və sessiya tarixçəsi','history',securityPanel==='history'?'active':'soft')+btn('securityReload','Yenilə','','soft')+'</div></nav>'
 if(securityPanel==='history'){html+='<div class="security-filters"><label>Axtar<input id="search" placeholder="İstifadəçi, qeyd və əməliyyat" value=""></label><label>Hadisə<select id="securityEvent"><option value="">Bütün hadisələr</option>'+Object.entries(securityEvents).map(([k,t])=>'<option value="'+k+'" '+(securityEvent===k?'selected':'')+'>'+t+'</option>').join('')+'</select></label>'+azDateField('af','Başlanğıc',af,'date',false,true)+azDateField('at','Son tarix',at,'date',false,true)+'<div class="security-range">'+btn('securityRange','Bu gün','today','soft')+btn('securityRange','7 gün','week','soft')+btn('securityRange','30 gün','month','soft')+btn('securityRange','Hamısı','all','soft')+'</div></div>'}
 html+='<div id="securityPage" data-security-panel="'+(securityPanel==='accounts'?'accounts':'history')+'">Yüklənir…</div>';clearTimeout(timer);timer=setTimeout(fill,100)
 }else if(tab==='h'){
 html+='<input id="search" placeholder="İşçi, əməliyyat və ya qeyd" value=""><label>Audit kateqoriyası<select id="auditCategory"><option value="">Bütün hadisələr</option><option value="security" '+(auditCategory==='security'?'selected':'')+'>Təhlükəsizlik və giriş</option><option value="work" '+(auditCategory==='work'?'selected':'')+'>Uçot əməliyyatları</option></select></label>'+azDateField('af','Başlanğıc',af,'date',false,true)+azDateField('at','Son tarix',at,'date',false,true)+btn('clearFilters','Sıfırla')+'</nav><div id="auditPage">Yüklənir…</div>';clearTimeout(timer);timer=setTimeout(fill,100)
 }else if(tab==='platform'){
  html+='</nav><div id="platformPreview" class="platform-preview"></div>'
 }else if(tab==='o'){
 html+='</nav><div id="reportCenter" class="report-center"></div>'
 }else if(archive||tab==='z'||tab==='rf'&&admin){html+=snapshotUI()}else if(tab==='r'){
 html+=monthFilters(false)+'</nav><div id="reportCenter" class="report-center"></div><h3 class="month-table-heading">Aktiv əməliyyatlar · '+p.length+'</h3>'+(p.length?table('p',p,true):'<article class="month-empty-state"><strong>Bu dövrdə aktiv əməliyyat yoxdur</strong><p>Tarixi və ya kompleks seçimini dəyişərək digər dövrlərə baxa bilərsiniz.</p></article>')
 }else if(tab==='about'){
 html+='</nav><div id="productAbout"></div>';
 }else if(tab==='a'){
 const appearance=can('settings')?'<label>Rəng mövzusu<select id="theme" aria-label="Görünüş">'+opts(['Açıq','Tünd','Matrix','Mavi'],({'':'Açıq',dark:'Tünd',matrix:'Matrix',blue:'Mavi'})[localStorage.theme||''])+'</select></label><label>Şrift ölçüsü<select id="fontScale">'+opts(['90%','100%','110%','120%','130%'],document.documentElement.dataset.scale+'%')+'</select></label>'+'<div class="settings-field"><span>Şüşə effekti</span>'+btn('glass',localStorage.glass==='1'?'Aktiv':'Bağlı','','soft')+'</div>'+'<label class="glass-opacity" for="glassOpacity"><span>Şüşə saydamlığı <output id="glassOpacityValue" for="glassOpacity">'+glassAmount()+'%</output></span><input id="glassOpacity" type="range" min="0" max="35" step="1" value="'+glassAmount()+'" aria-valuetext="'+glassAmount()+'%" '+(!document.body.classList.contains('glass')?'disabled':'')+'><small>0% — tam örtülü · 35% — ən saydam</small></label>'+settingsCenter.preferenceFields(tablePreferences)+'<label>Menyu görünüşü<select id="sidebarMode"><option value="expanded" '+(!sidebarCompact?'selected':'')+'>Geniş</option><option value="compact" '+(sidebarCompact?'selected':'')+'>Yığcam</option></select></label><div class="settings-reset">'+btn('resetAppearance','Görünüşü sıfırla','','soft')+btn('resetTablePrefs','Cədvəl ayarlarını sıfırla','','soft')+'</div>':''
 html+='</nav>'+settingsCenter.render({admin,btn,appearance,backup:can('backup')?btn('nav','Baza və ehtiyat nüsxə','db'):'',
 transfer:admin?btn('seal','Paket yarat')+(!snap&&!data.u.length?btn('openpack','Paketi bərpa et'):''):'',
 quality:admin,rfid:(snap&&admin?btn('source','Excel faylını seç'):'')+mirrorUI(),audit:admin})
 }else{
 const normalizedSearch=search.toLocaleLowerCase('az')
 let r={b:bs,p:ps,t:ts,u:units,h:data.h,d:tab==='d'?financeUi.debtRows(units,bs):[]}[tab].filter(x=>(!normalizedSearch||x.join(' ').toLocaleLowerCase('az').includes(normalizedSearch))&&(!filter||x.includes(filter)))
 html+='<label class="toolbar-field">Axtarış<input id="search" placeholder="'+(tab==='u'?'Mənzil ID, kod, sakin…':'Axtar · '+labels[tab])+'" value=""></label>'+('bp'.includes(tab)?'<select id="filter"><option value="">Hamısı</option>'+opts(tab==='b'?['Açıq','Qismən','Ödənilib']:['Aktiv','Ləğv','Bank','Nağd','Terminal'],filter)+'</select>':'')+btn('clearFilters','Sıfırla')+((tab==='u'?can('units.create')&&can('accounts'):can('invoice')||can(tab==='b'?'bills.create':'rates.create'))?({u:btn('unit','+ Mənzil'),b:btn('bill','Aylıq fakturalar'),t:btn('service','+ Tarif')}[tab]||''):'')+(tab==='p'&&can('pay')?btn('pay','+ Ödəniş'):'')+'</nav>'+(tab==='d'?cards({'Mənzil':r.length,'Açıq faktura':sum(r,5),'Borc':money(sum(r,8))}):'')+table(tab,r,true)
 }
 if(snap&&!archive&&'btprd'.includes(tab))html=html.replace('</header>','</header><p>Yerli uçot • Portal tarixçəsi və ilkin borc buraya daxil deyil.</p>');main.innerHTML=html+'<div class="workspace-footer" aria-label="Proqram məlumatı"><span data-workspace-product>Rahat İdarə</span><span data-workspace-version></span><span class="workspace-footer-session">Cari sessiya</span></div></section>';decorateWorkspace();if(tab==='platform'&&role==='admin')mountPlatformPreview(main.querySelector('#platformPreview'));const unitOptions=document.createElement('datalist');unitOptions.id='units';for(const r of data.u||[]){const option=document.createElement('option');option.value=String(r[0]??'');option.textContent=String(r[1]??'')+' '+String(r[11]??'');unitOptions.append(option)}main.append(unitOptions);hydrateDateFields(main);if(!printing)window.tableMenu?.restoreColumns(main,name)
const reportCenter=main.querySelector('#reportCenter');if(reportCenter){if(tab==='o')reporting.overview(reportCenter,{data,snap,can,visible,scopeState:localScope,onScopeChange:decorateWorkspace});else if(tab==='r')reporting.month(reportCenter,{bills:bs,payments:ps,from,to,block:scopeLabel()||'Bütün komplekslər'})};const archiveSummary=main.querySelector('#monthArchiveSummary');archiveSummaryPending=archiveSummary?reporting.archiveMonth(archiveSummary,{call,from,to,block,snap,pageResult:fill()}):null;const reportFrom=main.querySelector('[data-report-from]'),reportTo=main.querySelector('[data-report-to]');if(reportFrom)reportFrom.textContent=azDate.display(from);if(reportTo)reportTo.textContent=azDate.display(to);const printBlock=main.querySelector('[data-print-block]');if(printBlock)printBlock.textContent=(localScopePage()||tab==='o'?scopeLabel():block)||'Bütün komplekslər';const reportBlock=main.querySelector('[data-report-block]');if(reportBlock)reportBlock.textContent=block||'Bütün bloklar';if(tab==='a')settingsCenter.hydrateIdentity(main,myProfile,name,role);if(tab==='about'){const view=main.querySelector('#productAbout');if(view)productAbout.mount(view,aboutMeta&&{...aboutMeta,session_user:myProfile?.display||name,session_login:myProfile?.lastLogin?azDate.timestamp(myProfile.lastLogin):'Məlumat yoxdur'},aboutError);if(!aboutMeta&&!aboutError)void loadAbout()};const searchInput=main.querySelector('#search');if(searchInput)searchInput.value=search;const profileButton=main.querySelector('header button[data-a="profile"]');if(profileButton)headerUi.mount(profileButton,{name,fullName:settingsCenter.fullName(myProfile)||name,role:settingsCenter.roleLabel(role),avatar:settingsCenter.validAvatar(myProfile?.avatar)?myProfile.avatar:'',remembered:headerUi.accounts(localStorage),onProfile:openMyProfile,onPassword:()=>form('change','Şifrəni dəyiş',field('old','password')+field('pw','password')),onSwitch:(account,mode)=>openAccountSwitch(account,mode),onLogout:()=>leaveAccount(null),onError:notify});if(tab==='rc'&&admin)rfidRegistration.mount(main.querySelector('#rfidRegistration'),{call,notify,onSource:async()=>{await call('source');snap=null;await refresh()}})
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
 if(a==='sidebarToggle'&&role){sidebarCompact=!sidebarCompact;localStorage.setItem('ri.sidebar.compact',sidebarCompact?'1':'0');syncSidebar();return}
 if(a==='resetAppearance'&&can('settings')){localStorage.fontScale='100';localStorage.glass='0';localStorage.removeItem('rahat.glassOpacity');sidebarCompact=false;localStorage.setItem('ri.sidebar.compact','0');applyAppearance('');render();return}
 try{
 if(a==='authMode'&&!role&&!authFirst){authMode=['register','activate'].includes(v)?v:'login';paintAuth();return}
 if(a==='authTogglePassword'&&!role){const input=main.querySelector('input[name="'+(v==='confirmPw'?'confirmPw':'pw')+'"]');if(input){const show=input.type==='password';input.type=show?'text':'password';el.title=show?'Şifrəni gizlət':'Şifrəni göstər';el.setAttribute('aria-pressed',String(show));el.setAttribute('aria-label',show?'Şifrəni gizlət':'Şifrəni göstər')}return}
 if(a==='authReturn'&&!role&&authPrevious){authPreset=authPrevious;authRemember=false;authMode='login';paintAuth();main.querySelector('input[name=pw]')?.focus();return}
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
 if(a==='clearFilters'){if(localScopePage())resetLocalScope();search=filter=block=af=at=auditCategory='';onlyMissing=false;page=0;if(tab==='r')selectMonthRange(!local&&available('r').length?'archive':'current');else{from=mo+'-01';to=today}render();return}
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
 if(a==='securityHistory'&&can('audit')){tab='sec';securityPanel='history';search='';page=0;render();return}
 if(a==='securityPanel'&&can('audit')){securityPanel=v==='accounts'&&role==='admin'?'accounts':'history';search='';page=0;render();return}
 if(a==='securityReload'&&can('audit')){await securityPage();return}
 if(a==='securityRange'&&can('audit')){const end=azDate.today();const start=new Date(end+'T00:00:00Z');const days=v==='week'?6:v==='month'?29:0;start.setUTCDate(start.getUTCDate()-days);af=v==='all'?'':start.toISOString().slice(0,10);at=v==='all'?'':end;page=0;render();return}
 if(a==='staff'&&role==='admin'){staff=await call('staff');dlg.innerHTML='<h2>İstifadəçilər və səlahiyyətlər</h2><p>Yalnız proqramın yerli əməkdaş hesabları.</p><div class="actions">'+btn('user','Əməkdaş əlavə et')+btn('addAdmin','Administrator əlavə et','','soft')+btn('inviteList','Qeydiyyat müraciətləri','','soft')+'</div>'+settingsCenter.staffCards(staff.map(r=>r.map((x,i)=>i===5||i===6?azDate.timestamp(x):x)),name,btn,descriptions);settingsCenter.bindStaffFilter(dlg);dlg.showModal()}
 if(a==='grant'){let [n,r,g]=staff[+v];form('rights','İcazələr • '+esc(n),'<input type=hidden name=name value="'+esc(n)+'">'+settingsCenter.permissions(g.split(',').filter(Boolean),descriptions));settingsCenter.bindPermissions(dlg.querySelector('form'))}
 if(a==='profile')await openMyProfile()

 if(a==='missing'){onlyMissing=!onlyMissing;page=0;render()}
 if(a==='pdf'){try{await call('pdf',{index:Number(v)})}catch(e){if(dlg.open){let el=document.createElement('p');el.textContent='PDF açıla bilmədi. Faylı və qovluğu yoxlayın.';dlg.prepend(el)}else notify(e)}}
 if(['seal','openpack','preview'].includes(a))form(a,a==='seal'?'Şifrəli məlumat paketi':a==='preview'?'Excel və ixrac qovluğu':'Şifrəli paketi aç',a==='preview'?'<p>Reyestr faylını və yalnız uyğun ixraclar olan qovluğu seçin.</p>':'<p>Ən azı 12 simvol. Paketdə şəxsi məlumat var. PDF sənədləri şifrəli paketə daxildir.</p><label>Paket şifrəsi<input type=password required minlength=12 name=pw></label>','Davam et')

 if(a==='logout')await leaveAccount(null)
 if(a==='qualityNav'&&role==='admin'){if(!['u','rf','p','b'].includes(v))return;tab=v==='rf'?'rc':v;kind='';local=true;block='';onlyMissing=false;page=0;filter=search='';render();return}
 if(a==='nav'){if(!Object.hasOwn(labels,v)||!visible(v))return;kind=v==='z'?'Mənzillər':v==='r'?'Mədaxil':'Fakturalar';tab=v;local=false;if(v==='r')selectMonthRange(available('r').length?'archive':'current');block="";onlyMissing=false;page=0;filter=search='';render();window.scrollTo(0,0)}
 if(a==='prev'||a==='next'){if(a==='prev'&&page>0)page--;if(a==='next'&&(page+1)*size<+v)page++;if(tab==='r'&&!local&&main.querySelector('#results')){queueArchiveFill();return}render()}
 if(a==='print'&&can('export')){let old=size,n=page;printing=true;size=1e9;page=0;render();clearTimeout(timer);if(archiveSummaryPending)await archiveSummaryPending;else await fill();window.addEventListener('afterprint',()=>{printing=false;size=old;page=n;render()},{once:true});window.print()}
 if(a==='backup'||a==='export'){if(a==='export'&&(!from||!to||from>to))throw 'Tarix aralığını yoxlayın';el.textContent='Hazırlanır…';el.disabled=true;try{if(a==='export'&&localScopePage()&&(localScope.complex||localScope.building))throw 'Kompleks və bina üzrə Excel ixracı hələ qoşulmayıb';saved(await call(a,{from,to,block:localScopePage()?localScope.block:block}))}finally{render()}}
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
 if(op==='accountSwitch'){await leaveAccount(String(v.name||'').trim(),v.remember==='yes');return}
 if(op==='registrationRequest'){if(v.pw!==v.confirmPw)throw 'Şifrələr eyni olmalıdır.';await call(op,v);authMode='activate';paintAuth();notify('Müraciət göndərildi. Administratorun təsdiqini və aktivləşdirmə kodunu gözləyin.');return}
 if(op==='recoveryRequest'){await call(op,v);authMode='login';paintAuth();notify('Müraciət qəbul edildi. Hesab mövcuddursa administratora təqdim olunacaq.');return}
 if(op==='registerInvite'){const username=await call(op,{invite:authUi.code(el)});authMode='login';paintAuth();main.querySelector('input[name=name]').value=String(username);notify('Hesab aktivləşdirildi. Seçdiyiniz şifrə ilə daxil olun.');return}
 if(op==='login'||op==='init'){
  if(op!=='login'&&v.pw!==v.confirmPw)throw 'Şifrələr eyni olmalıdır.'
  if(op==='init')await call(op,{name:v.name,pw:v.pw})
  role=await call('login',{name:v.name.trim(),pw:v.pw});name=v.name.trim()
  if(op==='login'){headerUi.remember(localStorage,name,Boolean(v.rememberName));if(v.rememberName)localStorage.setItem('rahat.rememberName',name);else localStorage.removeItem('rahat.rememberName')}authPreset=null;authPrevious='';authRemember=false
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
 else if(dlg.open){dlg.querySelector('.error')?.remove();let p=document.createElement('p');p.className='error';p.setAttribute('role','alert');p.textContent=err;dlg.append(p)}else notify(err)}finally{button.disabled=false;el.removeAttribute('aria-busy');button.textContent=caption}
}
document.onchange=e=>{if(!role||main.dataset.page==='auth'||e.target.closest('.corporate-auth'))return;let {id,value:v}=e.target;if(!id)return;if(id==='af')af=azDate.parse(v);if(id==='at')at=azDate.parse(v);if(id==='auditCategory')auditCategory=['security','work'].includes(v)?v:'';if(id==='securityEvent')securityEvent=Object.hasOwn(securityEvents,v)?v:'';if(['tableDensity','tableZebra','defaultRows'].includes(id)&&can('settings')){saveTablePreferences({...tablePreferences,...(id==='tableDensity'?{density:v}:id==='tableZebra'?{zebra:v==='1'}:{rows:Number(v)})});return}if(id==='glassOpacity')return;if(id==='fontScale'){localStorage.fontScale=v.slice(0,-1);document.documentElement.dataset.scale=localStorage.fontScale;return}if(id==='sidebarMode'&&can('settings')){sidebarCompact=v==='compact';localStorage.setItem('ri.sidebar.compact',sidebarCompact?'1':'0');syncSidebar();return}if(id==='theme'){applyAppearance({'Açıq':'','Tünd':'dark','Matrix':'matrix','Mavi':'blue'}[v]);return}if(id==='kind'){kind=available(tab).find(x=>x===v)||available(tab)[0]||'';onlyMissing=false;search=''}if(id==='block')block=[...new Set((data.u||[]).map(r=>r[4]))].find(x=>x===v)||'';if(['scopeComplex','scopeBuilding','scopeBlock'].includes(id)&&localScopePage()){const key={scopeComplex:'complex',scopeBuilding:'building',scopeBlock:'block'}[id],rows=key==='complex'?data.u:key==='building'?reporting.scopeUnits(data.u,{complex:localScope.complex}):reporting.scopeUnits(data.u,{complex:localScope.complex,building:localScope.building}),values=reporting.scopeValues(rows,{complex:2,building:3,block:4}[key]);localScope[key]=values.includes(v)?v:'';if(key==='complex'){localScope.building='';localScope.block=''}else if(key==='building')localScope.block='';page=0;render();return}if(id==='size'){size=+v||1e9;if(tab==='r'&&!local&&main.querySelector('#results')){size=Math.min(size,200);page=0;queueArchiveFill();return}}if(id==='filter')filter=v;if(id==='from')from=azDate.parse(v);if(id==='to')to=azDate.parse(v);if(id==='search')return;page=0;render()}
function updateSearch(input){
 const {value,selectionStart,selectionEnd,selectionDirection}=input
 search=value;page=0;if(tab==='r'&&!local&&main.querySelector('#results')){queueArchiveFill();return}render()
 const next=document.querySelector('#search')
 if(next){next.focus();next.setSelectionRange(selectionStart,selectionEnd,selectionDirection)}
}
document.oninput=e=>{if(e.target.id==='glassOpacity'&&role&&can('settings')){const amount=glassAmount(e.target.value);localStorage.setItem('rahat.glassOpacity',String(amount));applyGlassAmount(amount);return}if(e.target.id==='search'&&!e.isComposing)updateSearch(e.target);if(e.target.id==='settingsSearch'){const term=e.target.value.toLocaleLowerCase('az');let visible=0;main.querySelectorAll('.settings-tile').forEach(tile=>{tile.hidden=!tile.textContent.toLocaleLowerCase('az').includes(term);if(!tile.hidden){visible++;tile.querySelector('.settings-symbol').textContent=String(visible).padStart(2,'0')}});main.querySelector('.settings-empty').hidden=visible>0}}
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
 canPageRefresh:target=>Boolean(role&&main.dataset.page!=='auth'&&!target.closest('form,.preview-form-grid,.branding-fields,.platform-content')&&!document.querySelector('dialog[open]')),
 pageRefresh:()=>refresh(),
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