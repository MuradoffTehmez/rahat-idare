function applyAppearance(value){
 if(!['dark','matrix'].includes(value))value=''
 document.body.className=value==='matrix'?'dark matrix':value
 localStorage.theme=value
 let glass=localStorage.glass==='1'&&!matchMedia('(forced-colors: active), (prefers-reduced-transparency: reduce)').matches
 document.body.classList.toggle('glass',glass);window.__TAURI__.core.invoke('appearance',{glass,dark:!!value}).then(ok=>document.body.classList.toggle('native',glass&&ok)).catch(()=>{})
}
let grants=[],syncing=false,lastConflict='',staff=[]
const can=k=>role==='admin'||grants.includes(k)
const descriptions={units:'Mənzillər',accounts:'Sakin hesabları',pdf:'PDF (hesablarla)',cards:'RFID baxış',payments:'Ödəniş tarixçəsi',pay:'Ödəniş yaz',invoice:'Tarif və faktura',reverse:'Ləğv',report:'Hesabat və maliyyə tarixçəsi',export:'İxrac və çap',audit:'Audit',settings:'Yerli görünüş sazlamaları',backup:'Tam baza arxivi • məxfi',users:'Əməkdaş yarat',edit:'Mənzil düzəlişi (mənzil və hesablarla)'}
const visible=k=>({a:true,z:true,h:can('audit'),o:can('report'),r:can('report'),u:can('units'),b:can('invoice')||can('report'),t:can('invoice')||can('report'),p:can('payments')||can('report')||can('pay'),d:can('report')&&can('units')})[k]
async function tick(){
 if(!role||syncing||!snap||!can('cards'))return
 syncing=true
 try{
 let changed=await call('refresh')
 if(changed||lastConflict){snap=await call('snapshot');lastConflict='';if(tab==='z'&&!dlg.open)render()}
 }catch(e){if(!lastConflict){lastConflict='Yenilənmə gözləyir • '+String(e);if(tab==='z')render()}}
 finally{syncing=false}
}
setInterval(async()=>{
 if(!role)return
 try{
 let current=await call('me')
 if([...current].sort().join()!==[...grants].sort().join()){dlg.close();await call('logout');snap=null;role='';data={};staff=[];await login();return}
 await tick()
 }catch(e){}
},30000)
function mirrorUI(){
 let m=snap?.sync
 return (lastConflict?'<p class="error">'+esc(lastConflict)+'</p>':'')+(m?'<details '+(kind==='RFID kartları'?'open':'')+'><summary>RFID • '+m.full+' / '+m.total+' mənzil • '+m.cards+' kart</summary><p>Son jurnal ID '+esc(m.current)+' · İlk natamam ID '+esc(m.next)+'</p><p>'+esc(m.time)+' · '+esc(m.path)+'</p>'+btn('v5','V5 qeydiyyat pəncərəsini aç')+'</details>':'')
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
'Admin kartları':'№|Status|RFID|Təyinat|Qeyd|Yoxlama|Admin|İcazə|Faktiki|Nəticə',
'Cihazlar':'Blok|Yer|İnventar|Obyekt|Model|Ad|IP|MAC|Seriya|Protokol|Status|Framework|Firmware|Wiegand|SD|DHCP|Maska|Gateway|DNS|Wi-Fi|İlkin|Cari|Format|Firewall|Qeyd',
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
const linked=k=>!['Admin kartları','Cihazlar','Giriş qrupları','Sistem strukturu','Mərtəbələr','Hesabat'].includes(k)
function snapshotRows(k,id='',limit=false){
 let arr=snap.tables[k]||[],pdf=k==='Hesab girişləri'&&can('pdf'),q=search.toLocaleLowerCase('az'),link=linked(k)
 let rows=arr.map((r,i)=>[r,i]).filter(([r])=>id?r[0]===id:(!onlyMissing||!link||!r[0])&&(!q||r.join(' ').toLocaleLowerCase('az').includes(q)))
 let keys=(headings[k]||'').split('|'),n=rows.length
 if(limit)rows=rows.slice(page*size,(page+1)*size)
 return '<div class="scroll"><table><thead><tr>'+(pdf?'<th>PDF</th>':'')+(link?'<th>Mənzil ID</th>':'')+keys.map(x=>'<th>'+esc(x)+'</th>').join('')+'</tr></thead><tbody>'+rows.map(([r,i])=>'<tr>'+(pdf?'<td>'+btn('pdf','Aç',i)+'</td>':'')+r.map((x,j)=>'<td>'+(link&&!j?(x?(id||!can('units')?esc(x):btn('u',x,x,'link')):'—'):esc(x))+'</td>').join('')+'</tr>').join('')+'</tbody></table></div>'+(limit?'<footer>'+n+' sətir '+btn('prev','‹')+(page+1)+' / '+Math.max(1,Math.ceil(n/size))+btn('next','›',n)+'<select id="size">'+opts([40,45,80,'Hamısı'],size>80?'Hamısı':size)+'</select></footer>':'')
}
function snapshotUI(){
 if(!snap)return '</nav><article>Tarixi məlumat yüklənməyib. Açılış balansı məlum deyil. '+(role==='admin'?btn('openpack','Paket aç')+btn('preview','Reyestr + ixraclar'):'')+'</article>'
 let s=snap.stats,t=snap.tables
 let names=['Fakturalar','Borclar','Mədaxil','Əlaqələr','Bölgü','Hesabat','Hesab girişləri','Sakin hesabları','Sakinlər','Mənzillər','Əmlaklar','Mərtəbələr','RFID kartları','Admin kartları','Əməliyyat jurnalı','Cihazlar','Giriş qrupları','Sistem strukturu'].filter(k=>t[k])
 if(!names.length)return '</nav><article>Baxış icazəsi yoxdur</article>';if(!names.includes(kind))kind=names[0]
 return '<select id="kind">'+names.map(k=>'<option value="'+esc(k)+'" '+(k===kind?'selected':'')+'>'+esc(k==='Mədaxil'?'Əməliyyatlar':k)+'</option>').join('')+'</select><input id="search" placeholder="Bütün sütunlarda axtar" value="'+esc(search)+'">'+(linked(kind)?btn('missing',onlyMissing?'Hamısı':'Əlaqəsizlər'):'')+'</nav><h3>'+esc(kind==='Mədaxil'?'Əməliyyatlar':kind)+' • '+esc(snap.time.slice(0,10))+' tarixində idxal edilib</h3>'+mirrorUI()+(can('report')?cards({'Hesablanıb':money(s.Hesablanıb),'Ödənib':money(s.Ödənib),'Borc':money(s.Qalıq),'Açıq faktura':s['Açıq faktura']})+'<p>Portal • yalnız oxu. Faktura bölgüləri natamamdır. «—» işarəsi mənzillə əlaqənin təsdiqlənmədiyini göstərir. Yerli əməliyyatlardan ayrıdır. Açılış balansı təsdiqlənməyib. Ödənişlərdə hər iki istiqamət və bütün statuslar var. Bölgü əhatəsi '+t.Bölgü.length+' / '+t.Mədaxil.length+'.</p>':'')+snapshotRows(kind,'',true)+'<details><summary>Yoxlama • saylar və mənbə SHA-256</summary>'+Object.entries(s).filter(([k])=>k.startsWith('Uyğunlaşmadı')||['Fərqli bölgü','Faktura tapılmadı','Kodsuz','Təkrar kod','PDF'].includes(k)).map(([k,v])=>esc(k)+' '+esc(v)).join(' · ')+'<hr>'+Object.entries(t).map(([k,v])=>esc(k)+' '+v.length).join(' · ')+'<p>'+snap.hashes.map(esc).join('<br>')+'</p></details>'
}
function related(id){return snap?['Hesab girişləri','Sakin hesabları','Borclar','Fakturalar','Mədaxil','Əlaqələr','RFID kartları','Əməliyyat jurnalı'].filter(k=>snap.tables[k]?.some(x=>x[0]===id)).map(k=>'<details '+(k==='Hesab girişləri'?'open':'')+'><summary>Portal • '+k+'</summary>'+snapshotRows(k,id)+'</details>').join(''):''}
const main=document.querySelector('main'),esc=x=>String(x??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;'),money=x=>(x/100).toLocaleString('az-AZ',{minimumFractionDigits:2,maximumFractionDigits:2})+' ₼',sum=(r,i)=>r.reduce((a,b)=>a+b[i],0),today=new Date(Date.now()-new Date().getTimezoneOffset()*60000).toISOString().slice(0,10),mo=today.slice(0,7)
let demo=false,role='',name='',data={},tab='o',block='',search='',page=0,size=40,from=mo+'-01',to=today,focus='',sheet,filter=''
const call=(op,v={})=>window.__TAURI__.core.invoke('api',{a:{op,demo,registry,...v}})
const labels={z:'Portal arxivi',o:'İcmal',u:'Mənzillər',t:'Xidmətlər',b:'Fakturalar',p:'Ödənişlər',d:'Borclar',r:'Ay sonu',h:'Audit',a:'Ayarlar'}
const cols={u:'ID|Kod|Kompleks / MTK|Bina|Blok|Mərtəbə|№|Növ|Sahə m²|Vəziyyət|Mülkiyyətçi|Sakin|Əlaqə|İstifadəçi',b:'№|Mənzil ID|Xidmət|Dövr|Verilib|Son tarix|Məbləğ|Ödənib|Qalıq|Status',p:'ID|Ödəyici|Mənzil ID|Məbləğ|Tarix|Status|Əməliyyat|Üsul|Operator|İstinad|Qeyd|Ləğv səbəbi',t:'ID|Mənzil ID|Xidmət|Tarif|Başlanğıc|Son',d:'Mənzil ID|Kod|Blok|Sakin|İlk son tarix|Açıq say|Hesablanıb|Ödənib|Borc',h:'ID|Vaxt UTC|İstifadəçi|Əməliyyat|Məlumat',x:'Ödəniş|Faktura|Məbləğ'}
const az={old:'Cari şifrə',code:'Yalnız ilkin kod',unit:'Mənzil ID',payer:'Ödəyici',amount:'Məbləğ (₼)',day:'Tarix',ref:'Unikal qəbz / istinad',note:'Qeyd',method:'Üsul',name:'İstifadəçi adı',pw:'Şifrə (10+ simvol)',title:'Xidmət adı',start:'İlk ay',finish:'Son ay',period:'Hesab ayı',issued:'Verilmə tarixi',due:'Son ödəmə tarixi',id:'Faktura № (boş — avtomatik)',reason:'Ləğv səbəbi',role:'Səlahiyyət',path:'Arxiv faylının tam yolu'}
const btn=(a,t,v='',c='')=>'<button class="'+c+'" data-a="'+a+'" data-v="'+esc(v)+'">'+esc(t)+'</button>',opts=(list,v)=>list.map(x=>'<option '+(x==v?'selected':'')+'>'+esc(x)+'</option>').join(''),field=(k,t='text',v='',required=true)=>'<label>'+esc(az[k]||k)+(Array.isArray(t)?'<select name="'+k+'">'+opts(t,v)+'</select>':'<input autocomplete="off" '+(k==='unit'?'list="units"':'')+' name="'+k+'" type="'+t+'" value="'+esc(v)+'" '+(required?'required':'')+'>')+'</label>'
const dlg=document.createElement('dialog');document.body.append(dlg)
function form(op,title,fields,ok='Yadda saxla'){dlg.innerHTML='<h2>'+title+'</h2><form data-op="'+op+'">'+fields+'<footer><button>'+ok+'</button><button type="button" data-a="close" class="soft">Bağla</button></footer></form>';dlg.showModal()}
function notify(e){let el=document.createElement('div');el.className='toast';el.textContent=e;document.body.append(el);el.onclick=()=>el.remove();setTimeout(()=>el.remove(),8000)}
async function login(){
 isolated=await call('isolated');const first=await call('status')
 main.innerHTML='<section class="login">'+brand+'<small>CAHAN İNŞAAT MMC • İKT</small><h1>Gənclər şəhəri</h1><p>'+(isolated?'SINAQ • ayrıca baza':registry?'Reyestr • Oflayn':'Əvvəlki yerli baza')+'</p><form data-op="'+(first?'init':'login')+'">'+field('name')+field('pw','password')+'<button>'+(first?'İlk administratoru yarat':'Daxil ol')+'</button></form>'+btn('profiles',registry?'Əvvəlki bazaya keç':'Reyestrə keç','','soft')+'<p>Muradov Təhməz</p></section>'
}
function table(k,list,limit=false){
 let r=limit?list.slice(page*size,(page+1)*size):list
 return '<div class="scroll"><table><thead><tr>'+cols[k].split('|').map(h=>'<th>'+h+'</th>').join('')+'</tr></thead><tbody>'+r.map(row=>'<tr>'+row.map((c,i)=>'<td>'+(i===0&&('upd'.includes(k)||k==='t'&&can('invoice'))&&!(dlg.open&&k==='u')?btn(k,c,row[0],'link'):({b:[6,7,8],p:[3],d:[6,7,8],x:[2],t:[3]}[k]||[]).includes(i)?money(c):esc(c))+'</td>').join('')+'</tr>').join('')+'</tbody></table>'+(r.length?'':'<p>Məlumat yoxdur</p>')+'</div>'+(limit?'<footer>'+list.length+' sətir '+btn('prev','‹')+(page+1)+' / '+Math.max(1,Math.ceil(list.length/size))+btn('next','›',list.length)+'<select id="size">'+opts([40,45,80,'Hamısı'],size>80?'Hamısı':size)+'</select></footer>':'')
}
const cards=o=>'<div class="cards">'+Object.entries(o).map(([t,v])=>'<article>'+t+'<strong>'+v+'</strong></article>').join('')+'</div>'
async function refresh(){data=await call('list');if(snap===null)snap=await call('snapshot');render();tick()}
function render(){
 let admin=role==='admin',units=data.u.filter(r=>!block||r[4]===block),ids=new Set(units.map(r=>r[0])),bs=data.b.filter(r=>!block||ids.has(r[1])),ps=data.p.filter(r=>!block||ids.has(r[2])),ts=data.t.filter(r=>!block||ids.has(r[1])),inRange=d=>d>=from&&d<=to,p=ps.filter(r=>inRange(r[4])&&r[5]==='Aktiv'),b=bs.filter(r=>inRange(r[4])),debt=units.map(r=>{let l=bs.filter(x=>x[1]===r[0]),o=l.filter(x=>x[8]);return [r[0],r[1],r[4],r[11]||r[10],o.map(x=>x[5]).sort()[0],o.length,...[6,7,8].map(i=>sum(l,i))]}).filter(r=>r[8])
 let html='<aside>'+brand+'<small>GƏNCLƏR ŞƏHƏRİ</small>'+Object.entries(labels).filter(([k])=>visible(k)).map(([k,t])=>btn('nav',t,k,k===tab?'active':'')).join('')+'<small>Muradov Təhməz</small></aside><section><header><b>'+(isolated?'SINAQ • ':tab==='z'?'':'Yerli • ')+labels[tab]+'</b>'+btn('profile',name,'','soft')+(can('export')?btn('print','PDF / Çap'):'')+'</header><h2 class="print">Gənclər şəhəri • '+labels[tab]+' '+esc(block)+'</h2><nav>'
 if(!'ahz'.includes(tab))html+='<select id="block"><option value="">Bütün bloklar</option>'+opts([...new Set(data.u.map(x=>x[4]))],block)+'</select>'
 if(tab==='z'){html+=snapshotUI()}else if('or'.includes(tab)){
 let total=sum(b,6),paid=sum(b,7),income=sum(p,3),before=sum(bs.filter(x=>x[4]<from),6)-sum(ps.filter(x=>x[4]<from&&x[5]==='Aktiv'),3)
 html+='<input type="date" id="from" value="'+from+'"> — <input type="date" id="to" value="'+to+'">'+(can('export')?btn('export','Excel • hesabat'):'')+(can('backup')?btn('backup','Arxivlə'):'')+'</nav><h3>'+from+' — '+to+' · '+esc(block||'Bütün bloklar')+'</h3>'+cards({'Mədaxil':money(income),'Dövrün fakturaları':money(total),'Əvvəlki borc':money(before),'Dövr sonu borc':money(before+total-income),...Object.fromEntries(['Nağd','Bank','Terminal','Digər'].map(m=>[m,money(sum(p.filter(x=>x[7]===m),3))]))})+'<h3>Dövrün fakturaları üzrə cari vəziyyət</h3>'+cards({'Bağlı / açıq':b.filter(x=>!x[8]).length+' / '+b.filter(x=>x[8]).length,'Yığım':total?(100*paid/total).toFixed(1)+'%':'—','Qalıq':money(total-paid),'Ümumi borc':money(sum(bs,8))})+'<h3>Aylıq mədaxil • son 6 aktiv ay</h3>'+[...new Set(ps.filter(x=>x[5]==='Aktiv').map(x=>x[4].slice(0,7)))].sort().slice(-6).map(m=>'<article>'+m+'　'+money(sum(ps.filter(x=>x[5]==='Aktiv'&&x[4].startsWith(m)),3))+'</article>').join('')+'<h3>Əməliyyatlar • '+p.length+'</h3>'+table('p',tab==='o'?p.slice(0,8):p)+'<p>Daxili hesabat • Ləğv edilənlər çıxılıb. Depozit qəbul edilmir.</p>'
 }else if(tab==='a'){
 html+=(can('settings')?'<select id="theme" aria-label="Görünüş">'+opts(['Açıq','Tünd','Matrix'],({'':'Açıq',dark:'Tünd',matrix:'Matrix'})[localStorage.theme||''])+'</select>'+btn('glass','Şüşə effekti • '+(localStorage.glass==='1'?'Aktiv':'Bağlı')):'')+(admin&&snap?btn('seal','Şifrəli paket yarat'):'')+btn('change','Şifrəni dəyiş')+(can('users')?btn('user','Hesab əlavə et')+btn('staff','Səlahiyyətlər'):'')+(can('backup')?btn('backup','Ehtiyat nüsxə'):'')+(admin?btn('restore','Bərpa et')+(snap?btn('source','RFID mənbəyi'):''):'')+'</nav><article>'+brand+'<h2>Gənclər şəhəri</h2>Muradov Təhməz Seyran oğlu / İKT Departamenti<p>Cahan İnşaat MMC • 0.2.0 • Oflayn</p></article>'
 }else{
 let r={b:bs,p:ps,t:ts,u:units,h:data.h,d:debt}[tab].filter(x=>x.join(' ').toLocaleLowerCase('az').includes(search.toLocaleLowerCase('az'))&&(!filter||x.includes(filter)))
 html+='<input id="search" placeholder="Axtar…" value="'+esc(search)+'">'+('bp'.includes(tab)?'<select id="filter"><option value="">Hamısı</option>'+opts(tab==='b'?['Açıq','Qismən','Ödənilib']:['Aktiv','Ləğv','Bank','Nağd','Terminal'],filter)+'</select>':'')+((tab==='u'?can('edit')&&can('accounts'):can('invoice'))?({u:btn('unit','+ Mənzil')+btn('read','Excel idxalı'),b:btn('bill','Aylıq fakturalar'),t:btn('service','+ Tarif')}[tab]||''):'')+(tab==='p'&&can('pay')?btn('pay','+ Ödəniş'):'')+'</nav>'+(tab==='d'?cards({'Mənzil':r.length,'Açıq faktura':sum(r,5),'Borc':money(sum(r,8))}):'')+table(tab,r,true)
 }
 if(snap&&tab!=='z')html=html.replace('</header>','</header><p>Yerli uçot • Portal tarixçəsi və ilkin borc buraya daxil deyil.</p>');main.innerHTML=html+'</section><datalist id="units">'+data.u.map(r=>'<option value="'+esc(r[0])+'">'+esc(r[1]+' '+r[11])+'</option>').join('')+'</datalist>'
}

const keys=cols.u.split('|')
function mapping(){
 let defaults=['id','kod','kompleks','bina','blok','mərtəbə','nömrə','növ','sahə','vəziyyət','mülkiyyətçi','sakin','əlaqə','istifadəçi']
 form('map','Sütunları uyğunlaşdırın',keys.map((k,i)=>'<label>'+k+'<select name="'+i+'"><option value="">—</option>'+sheet[0].map((c,j)=>'<option value="'+j+'" '+([k,defaults[i]].some(x=>x.toLocaleLowerCase('az')===c.toLocaleLowerCase('az'))?'selected':'')+'>'+esc(c)+'</option>').join('')+'</select></label>').join(''),'Ön baxış')
}
dlg.onclose=()=>{if(!dlg.open)dlg.replaceChildren()}
document.onclick=async e=>{
 const el=e.target.closest('button[data-a]');if(!el)return
 let {a,v}=el.dataset
 try{
 if(a==='close')dlg.close()
 if(a==='glass'&&can('settings')){localStorage.glass=localStorage.glass==='1'?'0':'1';applyAppearance(localStorage.theme);render()}
 if(a==='theme'){document.body.classList.toggle('dark');localStorage.theme=document.body.className}
 if(a==='v5'&&confirm('Bu kompüterdə Chrome V5 açılsın? Kart təsdiqi yalnız V5-də əl ilə edilir.'))await call('v5')
 if(a==='source'){await call('source');snap=null;await refresh();notify('RFID mənbəyi yoxlanıldı')}
 if(a==='staff'){staff=await call('staff');dlg.innerHTML='<h2>Yerli əməkdaşlar</h2>'+staff.map(([n,r,g],i)=>'<article>'+esc(n)+' • '+esc(r)+' '+(r!=='admin'&&role==='admin'?btn('grant','İcazələr',i):'')+'<p>'+esc(g)+'</p></article>').join('')+btn('close','Bağla');dlg.showModal()}
 if(a==='grant'){let [n,r,g]=staff[+v];form('rights','İcazələr • '+esc(n),'<input type=hidden name=name value="'+esc(n)+'">'+Object.entries(descriptions).map(([k,t])=>'<label><input type=checkbox name=right value="'+k+'" '+(g.split(',').includes(k)?'checked':'')+'>'+t+'</label>').join(''))}
 if(a==='profile'){dlg.innerHTML='<h2>'+esc(name)+'</h2><p>'+esc(role)+' • '+(isolated?'SINAQ':registry?'Reyestr':'Yerli')+'</p>'+btn('change','Şifrəni dəyiş')+btn('logout','Çıxış')+btn('close','Bağla');dlg.showModal()}
 if(a==='profiles'){registry=!registry;await login()}
 if(a==='missing'){onlyMissing=!onlyMissing;page=0;render()}
 if(a==='pdf'){try{await call('pdf',{index:Number(v)})}catch(e){if(dlg.open){let el=document.createElement('p');el.textContent='PDF açıla bilmədi. Faylı və qovluğu yoxlayın.';dlg.prepend(el)}else notify(e)}}
 if(['seal','openpack','preview'].includes(a))form(a,a==='seal'?'Şifrəli məlumat paketi':a==='preview'?'Excel və ixrac qovluğu':'Şifrəli paketi aç',a==='preview'?'<p>Reyestr faylını və yalnız uyğun ixraclar olan qovluğu seçin.</p>':'<p>Ən azı 12 simvol. Paketdə şəxsi məlumat var. PDF sənədləri şifrəli paketə daxildir.</p><label>Paket şifrəsi<input type=password required minlength=12 name=pw></label>','Davam et')
 if(a==='demo'){demo=!demo;await login()}
 if(a==='logout'){dlg.close();await call('logout');snap=null;grants=[];staff=[];lastConflict='';data={};pending=[];sheet=null;role=name=search=block=filter='';tab='o';page=0;await login()}
 if(a==='nav'){tab=v;onlyMissing=false;page=0;filter=search='';render()}
 if(a==='prev'||a==='next'){if(a==='prev'&&page>0)page--;if(a==='next'&&(page+1)*size<+v)page++;render()}
 if(a==='print'&&can('export')){let old=size,n=page;size=1e9;page=0;render();window.addEventListener('afterprint',()=>{size=old;page=n;render()},{once:true});window.print()}
 if(a==='backup'||a==='export'){if(!from||!to||from>to)throw 'Tarix aralığını yoxlayın';let path=await call(a,{from,to,block});dlg.innerHTML='<h2>Fayl saxlandı</h2><p>'+esc(path)+'</p>'+btn('close','Bağla');dlg.showModal()}
 if(a==='restore')form(a,'Məlumatları arxivlə əvəz et','<p>Əvvəlcə cari baza arxivlənəcək. Hesablar və audit qalacaq.</p>'+field('path'),'Bərpa et')
 if(a==='change')form(a,'Yeni şifrə',field('old','password')+field('pw','password'))
 if(a==='code')form(a,'İlkin kod • əvvəlki kod əvəz ediləcək',field('unit','text',v)+field('code','password'))
 if(a==='reveal'){try{let code=await call(a,{unit:v});dlg.innerHTML='<h2>'+esc(v)+' • 15 saniyə</h2><strong>'+esc(code)+'</strong>'+btn('close','Bağla');let node=dlg.querySelector('strong');setTimeout(()=>node.remove(),15000)}catch(err){dlg.innerHTML=esc(err)+btn('close','Bağla')}}
 if(a==='user')form(a,'Yerli hesab',field('name')+field('pw','password')+field('role',role==='admin'?['reviewer','operator','admin']:['reviewer','operator']))
 if(a==='edit'){let r=data.u.find(x=>x[0]===v);form(a,'Mənzil məlumatları',keys.map((k,i)=>field(k,'text',r[i],[0,1,4,6].includes(i))).join(''));dlg.querySelector('input').readOnly=true}
 if(a==='unit')form(a,'Yeni mənzil',keys.map((k,i)=>field(k,'text','',[0,1,4,6].includes(i))).join(''))
 if(a==='read'){sheet=await call('read');if(sheet?.length)mapping()}
 if(a==='bill')form(a,'Bütün aktiv tariflər üzrə',field('period','month',mo)+field('issued','date',today)+field('due','date',today),'Fakturaları yarat')
 if(a==='pay')form(a,'Ödəniş • əvvəl ən köhnə borc',field('unit','text',v)+field('payer')+field('amount')+field('day','date',today)+field('method',['Nağd','Bank','Terminal','Digər'])+field('ref')+field('id','text','',false)+field('note','text','',false),'Ödənişi qeyd et')
 if(a==='service')form(a,'Aylıq tarif',field('unit','text',v)+field('title','text','Bina xidməti')+field('amount')+field('start','month',mo)+field('finish','month','',false))
 if(a==='t'&&can('invoice'))form('end','Tarifi bitir #'+Number(v),'<input type=hidden name=id value="'+Number(v)+'">'+field('finish','month',mo))
 if(a==='p'){let r=data.p.find(x=>x[0]==v);let h=table('x',data.x.filter(x=>x[0]==v))
 if(can('reverse')&&r[5]==='Aktiv')form('reverse','Qəbz #'+Number(v),h+'<input type=hidden name=id value="'+Number(v)+'">'+field('reason'),'Ödənişi ləğv et')
 else{dlg.innerHTML=h+btn('close','Bağla');dlg.showModal()}}
 if(a==='u'||a==='d'){let r=data.u.find(x=>x[0]===v),b=data.b.filter(x=>x[1]===v)
 dlg.innerHTML='<h2>'+esc(v)+' • '+money(sum(b,8))+' yerli borc</h2>'+related(v)+keys.map((k,i)=>'<p>'+k+'　<b>'+esc(r[i])+'</b></p>').join('')+table('t',data.t.filter(x=>x[1]===v))+table('b',b)+table('p',data.p.filter(x=>x[2]===v))+(can('pay')?btn('pay','Ödəniş',v):'')+(can('edit')&&can('accounts')?btn('edit','Düzəliş',v):'')+(can('invoice')?btn('service','Tarif',v):'')+(role==='admin'?btn('code','İlkin kodu yaz',v)+btn('reveal','Kodu göstər',v):'')+btn('close','Bağla');dlg.showModal()}
 }catch(e){notify(e)}
}
let pending=[]
document.onsubmit=async e=>{
 e.preventDefault();let el=e.target,op=el.dataset.op,v=Object.fromEntries(new FormData(el)),button=el.querySelector('button')
 if(button.disabled)return;button.disabled=true
 try{
 if(op==='login'||op==='init'){if(op==='init')await call(op,v);role=await call('login',v);name=v.name;grants=await call('me');tab=registry?'z':visible('o')?'o':'a';await refresh();return}
 if(op==='pay'&&!confirm(v.unit+' • '+v.payer+' • '+v.amount+' ₼ • '+v.method+' • '+v.ref+'\nÖdənişi təsdiqləyirsiniz?'))return
 if(op==='reverse'&&!confirm('Ödəniş ləğv edilsin?'))return
 if(op==='map'||op==='unit'){
 pending=op==='map'?sheet.slice(1).filter(r=>r.some(Boolean)).map(r=>keys.map((_,i)=>r[v[i]]||'')):[keys.map(k=>v[k].trim())]
 let ids=new Set(data.u.map(x=>x[0])),codes=new Set(data.u.map(x=>x[1]))
 if(!pending.length)throw 'Boş siyahı'
 pending.forEach((r,i)=>{if([0,1,4,6].some(j=>!r[j])||ids.has(r[0])||codes.has(r[1]))throw 'Təkrar ID / kod və ya boş sahə • sətir '+(i+2);ids.add(r[0]);codes.add(r[1])})
 form('import',pending.length+' mənzil • ilk 20 sətir',table('u',pending.slice(0,20)),'Təsdiqlə');return
 }
 if(op==='rights')v.rights=new FormData(el).getAll('right')
 if(op==='preview'||op==='openpack'){
 let result=await call(op,v)
 form('commit','Ön baxış • yalnız boş bazaya',(op==='openpack'?'<label>Paket şifrəsini təkrarlayın<input type=password name=pw required></label>':'')+'<div class="scroll">'+Object.entries(result.counts).map(([k,v])=>esc(k)+' • '+Number(v)).join('<br>')+'<p>Borc '+money(result.stats.Qalıq)+'</p>'+Object.entries(result.stats).filter(([k])=>k.startsWith('Uyğunlaşmadı')||['Təkrar kod','Kodsuz','PDF','Fərqli məbləğ'].includes(k)).map(([k,v])=>esc(k)+' • '+Number(v)).join('<br>')+'</div>','İdxalı təsdiqlə');return}
 if(op==='seal'){let path=await call(op,v);dlg.innerHTML='<h3>Yoxlanmış paket</h3><p>'+esc(path)+'</p>'+btn('close','Bağla');return}
 if(op==='commit'||op==='restore')snap=null
 if(op==='edit')v.row=keys.map(k=>v[k].trim())
 if(op==='import')v.rows=pending
 if(v.amount){if(!/^\d{1,8}([.,]\d{1,2})?$/.test(v.amount))throw 'Məbləğ düzgün deyil';v.amount=Math.round(Number(v.amount.replace(',','.'))*100)}
 button.textContent='İcra edilir…';let res=await call(op,v);dlg.close();sheet=null;pending=[];notify('Saxlandı '+(res||''));await refresh()
 }catch(err){if(dlg.open){dlg.querySelector('.error')?.remove();let p=document.createElement('p');p.className='error';p.textContent=err;dlg.append(p)}else notify(err)}finally{button.disabled=false;if(button.textContent==='İcra edilir…')button.textContent='Təsdiqlə'}
}
document.onchange=e=>{let {id,value:v}=e.target;if(!id)return;if(id==='theme'){applyAppearance({'Açıq':'','Tünd':'dark','Matrix':'matrix'}[v]);return}if(id==='kind'){kind=v;onlyMissing=false;search=''}if(id==='block')block=v;if(id==='size')size=+v||1e9;if(id==='filter')filter=v;if(id==='from')from=v;if(id==='to')to=v;if(id==='search')return;page=0;render()}
document.oninput=e=>{if(e.target.id==='search'){search=e.target.value;page=0;render();let el=document.querySelector('#search');el.focus();el.setSelectionRange(search.length,search.length)}}
applyAppearance(localStorage.theme||'');login().catch(notify)

