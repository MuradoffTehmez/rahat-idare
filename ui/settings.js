(function(root){
 const esc=v=>String(v??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;').replaceAll('>','&gt;').replaceAll("'","&#39;")
 const roleLabel=r=>({admin:'Administrator',operator:'Operator',reviewer:'Baxış istifadəçisi'})[r]||'Naməlum'
 const statusLabel=s=>({0:'Deaktiv',1:'Aktiv',2:'Bloklanmış'})[Number(s)]||'Naməlum'
 const fullName=p=>[p?.first,p?.last].filter(Boolean).join(' ')||p?.display||p?.username||''
 const validAvatar=value=>typeof value==='string'&&value.length<=160000&&/^data:image\/jpeg;base64,\/9j\/[A-Za-z0-9+/=]+$/.test(value)
 const avatar=p=>validAvatar(p?.avatar)?'<img class="profile-avatar" alt="Profil şəkli" src="'+esc(p.avatar)+'">':'<span class="profile-avatar profile-initials" aria-label="Profil şəkli yoxdur">'+esc(fullName(p).split(/\s+/).slice(0,2).map(x=>x[0]?.toLocaleUpperCase('az')).join('')||'?')+'</span>'
 const roles=(current='reviewer')=>'<label>Rol<select name="role">'+['reviewer','operator','admin'].map(r=>'<option value="'+r+'" '+(current===r?'selected':'')+'>'+roleLabel(r)+'</option>').join('')+'</select></label>'
 const templates={supervisor:{name:"Supervayzer",rights:["units","accounts","cards","infrastructure","report","payments","bills.view","debt.view","rates.view","settings"]},accountant:{name:"Mühasib",rights:["units","payments","pay","bills.view","bills.create","debt.view","rates.view","report","payments.export","bills.export","debt.export","settings"]},rfid:{name:"RFID operatoru",rights:["units","cards","cards.export","settings"]},auditor:{name:"Auditor",rights:["units","payments","bills.view","debt.view","rates.view","report","settings"]},viewer:{name:"Baxış istifadəçisi",rights:["units","settings"]}};
 const roleTemplate=(role,rights)=>role==="admin"?"Administrator":Object.values(templates).find(t=>t.rights.length===rights.length&&t.rights.every(k=>rights.includes(k)))?.name||"Fərdi icazələr";
 const sessionHours=current=>`<label>Fəaliyyətsizlik müddəti<select name="hours">${[1,8,12,24,48,72,168].map(h=>`<option value="${h}" ${Number(current)===h?"selected":""}>${h} saat</option>`).join("")}</select></label>`;
 function permissions(grants,descriptions){const groups=[["Baxış və məlumat",["units","accounts","pdf","reveal","cards","infrastructure","payments","bills.view","debt.view","rates.view","report"]],["Yaratma və düzəliş",["pay","invoice","reverse","edit","units.create","rates.create","rates.edit","bills.create"]],["İxrac və sistem",["export","settings","backup","cards.export","payments.export","bills.export","debt.export","units.export","accounts.export","infrastructure.export","rates.export"]]];return `<div class="permission-editor"><label>Rol şablonu<select data-role-template><option value="">Fərdi seçim</option>${Object.entries(templates).map(([k,t])=>`<option value="${k}">${t.name}</option>`).join("")}</select></label><p>Şablon yalnız işarələri dəyişir. İcazələr yadda saxladıqdan sonra qüvvəyə minir. RFID qeydiyyatı administratora məxsus qalır.</p><div class="permission-groups">${groups.map(([label,keys])=>`<fieldset class="permission-group"><legend>${label}</legend>${keys.map(k=>`<label class="permit"><input type="checkbox" name="right" value="${k}" ${grants.includes(k)?"checked":""}>${esc(descriptions[k]||k)}</label>`).join("")}</fieldset>`).join("")}</div></div>`}
 function bindPermissions(form){const select=form.querySelector("[data-role-template]");if(!select)return;select.onchange=()=>{const t=templates[select.value];if(!t)return;for(const input of form.querySelectorAll("[name=right]"))input.checked=t.rights.includes(input.value)};form.querySelectorAll("[name=right]").forEach(input=>input.addEventListener("change",()=>{select.value=""}));const role=form.querySelector("[name=role]");if(role){const sync=()=>{const admin=role.value==="admin";select.disabled=admin;for(const input of form.querySelectorAll("[name=right]")){input.disabled=admin;if(admin)input.checked=false;}if(admin)select.value=""};role.addEventListener("change",sync);sync()}}
 function newAccountFields(admin,field,descriptions){
  const profile='<label>Ad<input name="first" maxlength="100"></label><label>Soyad<input name="last" maxlength="100"></label><label>Vəzifə<input name="jobTitle" maxlength="160"></label>'
  return '<div class="account-fields-heading"><strong>Hesab və profil məlumatları</strong><small>İstifadəçi adı və şifrə məcburidir.</small></div>'+field('name')+field('pw','password')+profile+(admin?'<label>Sistem rolu<input value="Administrator" readonly><input type="hidden" name="role" value="admin"></label><div class="admin-rights-notice"><strong>Tam idarəetmə səlahiyyəti</strong><p>Administrator bütün sistem icazələrinə malikdir. Ayrı-ayrı icazə seçimi tələb olunmur.</p></div>':'<label>Sistem rolu<select name="role"><option value="reviewer">Baxış istifadəçisi</option><option value="operator">Operator</option></select></label>'+permissions([],descriptions))
 }
 function inviteFields(field,descriptions){
  return '<p>Kod 15 dəqiqə etibarlıdır, yalnız bir dəfə istifadə olunur. Əməkdaş müraciətdə ad və soyadını yazıb. Şifrəni qeydiyyat zamanı özü seçib.</p>'+field('name')+'<label>Vəzifə<input name="jobTitle" maxlength="160"></label><label>Sistem rolu<select name="role"><option value="reviewer">Baxış istifadəçisi</option><option value="operator">Operator</option></select></label>'+permissions([],descriptions)
 }
 const statuses=current=>'<label>Hesab statusu<select name="status">'+[1,0,2].map(s=>'<option value="'+s+'" '+(Number(current)===s?'selected':'')+'>'+statusLabel(s)+'</option>').join('')+'</select></label>'
 function render(c){
  let number=0
  const tile=(label,icon,desc,body)=>body?'<article class="settings-tile'+(icon==='02'?' settings-appearance':'')+'" data-tone="'+icon+'"><div class="settings-tile-heading"><span class="settings-symbol" aria-hidden="true">'+String(++number).padStart(2,'0')+'</span><div><h3>'+label+'</h3><p>'+desc+'</p></div></div><div class="actions">'+body+'</div></article>':''
  return '<div class="settings-center"><div class="settings-hero"><div><small>RAHAT İDARƏ · İDARƏETMƏ MƏRKƏZİ</small><h2>Ayarlar</h2><p>Hesab, görünüş və sistem idarəetməsi bir yerdə.</p></div><span class="settings-badge">● Oflayn</span></div>'+
   '<div class="settings-identity"><span class="profile-avatar profile-initials" data-settings-avatar aria-label="Profil şəkli yoxdur">?</span><div><small>CARİ İSTİFADƏÇİ</small><h3 data-settings-name></h3><p data-settings-title></p><span class="settings-badge" data-settings-role></span></div></div>'+
   '<label class="settings-search">Ayarları axtar<input id="settingsSearch" placeholder="Məsələn, istifadəçi, tema, RFID…" autocomplete="off"></label><div class="settings-dashboard">'+
   tile('Görünüş və cədvəllər','02','Mövzu, şrift, şüşə effekti və cədvəl seçimləri.',c.appearance)+
   tile('İstifadəçilər və rollar','01','Əməkdaş hesabları, status və idarəetmə.',c.admin?c.btn('securityAudit','Hesablar və rollar'):c.btn('profile','Öz profilimi redaktə et'))+
   tile('Ehtiyat nüsxə','03','Yerli bazanın təhlükəsiz saxlanması.',c.backup)+
   tile('Məlumat paketi','04','Şifrəli məlumat köçürməsi.',c.transfer)+
   tile('Məlumat keyfiyyəti','08','Natamam və təkrarlanan qeydlər, maliyyə tutuşdurması.',c.quality?c.btn('nav','Məlumat keyfiyyəti','quality','soft'):'')+
     tile('RFID və inteqrasiya','05','Yerli Excel reyestrinin vəziyyəti.',(c.admin?c.btn('nav','İnteqrasiya mərkəzi','integrations'): '')+c.rfid)+
   tile('Təhlükəsizlik və audit','07','Giriş cəhdləri, sessiya hadisələri və əməliyyat tarixçəsi.',c.audit?c.btn('securityHistory','Təhlükəsizlik mərkəzi'):'')+
   tile('Sistem və dəstək','06','Versiya, müəllif və texniki dəstək.',c.btn('nav','Sistem və dəstək','support'))+
   '</div><p class="settings-empty" hidden>Nəticə tapılmadı.</p></div>'
 }
 // Account data never enters the settings HTML string. Assign literal text and a validated image URL.
 function hydrateIdentity(container,profile,name,role){
  const identity=container.querySelector('.settings-identity');if(!identity)return
  const person=profile||{username:name,role}
  identity.querySelector('[data-settings-name]').textContent=fullName(person)
  identity.querySelector('[data-settings-title]').textContent=person.title||roleLabel(role)
  identity.querySelector('[data-settings-role]').textContent=roleLabel(role)
  const target=identity.querySelector('[data-settings-avatar]')
  if(validAvatar(person.avatar)){const img=document.createElement('img');img.className='profile-avatar';img.alt='Profil şəkli';img.src=person.avatar;target.replaceWith(img)}
  else target.textContent=fullName(person).split(/\s+/).slice(0,2).map(x=>x[0]?.toLocaleUpperCase('az')).join('')||'?'
 }
 function profileFields(p,admin,context={}){
  const input=(key,label,value,max,readOnly=false)=>'<label>'+label+'<input name="'+key+'" value="'+esc(value)+'" maxlength="'+max+'" '+(readOnly?'readonly':'')+'></label>'
  const optional=(label,placeholder)=>'<label>'+label+'<input type="text" maxlength="120" placeholder="'+esc(placeholder)+'" autocomplete="off" data-profile-preview></label>'
  const choice=(label,values)=>'<label>'+label+'<select data-profile-preview><option value="">Seçilməyib</option>'+([...new Set((values||[]).filter(v=>typeof v==='string'&&v.trim()))].map(v=>'<option value="'+esc(v)+'">'+esc(v)+'</option>').join(''))+'</select></label>'
  const hero='<div class="profile-editor"><div data-avatar-preview>'+avatar(p)+'</div><div><h3>'+esc(fullName(p))+'</h3><p>'+esc(roleLabel(p.role))+' · '+esc(p.username)+'</p><div class="profile-photo-actions"><input type="file" accept="image/jpeg,image/png,image/webp" data-avatar-file hidden><button type="button" data-avatar-pick>Şəkil seç</button><button type="button" data-avatar-clear class="soft">Şəkli sil</button></div><small class="profile-photo-note" data-avatar-name>JPEG, PNG, WebP · maksimum 10 MB</small><p class="error" data-avatar-error role="status"></p></div></div>'
  const hidden='<input type="hidden" name="avatar" value="'+esc(p.avatar||'')+'">'
  const section=(title,sub,body,tone)=>'<section class="profile-section" role="tabpanel" id="profile-pane-'+tone+'" aria-labelledby="profile-tab-'+tone+'" data-profile-tone="'+tone+'" '+(tone==='people'?'':'hidden')+'><div class="profile-section-head"><h3>'+title+'</h3><p>'+sub+'</p></div><div class="profile-field-grid">'+body+'</div></section>'
  const personal=section('Şəxsi məlumatlar','Profil adı və görünüş məlumatları.',input('first','Ad',p.first,100)+input('last','Soyad',p.last,100)+optional('Ata adı','Könüllü · sonra qoşulacaq')+optional('Əlaqə nömrəsi','Könüllü · sonra qoşulacaq'),'people')
  const workplace=section('İş yeri və təyinat','Yeni sahələr könüllü önizləmədir; hələ məlumat bazasına saxlanmır.',input('title','Vəzifə',p.title,160,!admin)+optional('Təşkilat / şirkət','Könüllü')+optional('Departament / şöbə','Könüllü')+choice('Kompleks / MTK',context.complexes)+choice('Bina',context.buildings)+optional('İş nöqtəsi / ofis','Könüllü'),'property')
  const account=section('Hesab və təhlükəsizlik','İstifadəçi adı və sistem rolu yalnız səlahiyyətli qaydada dəyişdirilir.','<label>İstifadəçi adı<input value="'+esc(p.username||'')+'" readonly></label><label>Sistem rolu<input value="'+esc(roleLabel(p.role))+'" readonly></label><label>Son giriş<input value="'+esc(context.lastLoginLabel||'Məlumat yoxdur')+'" readonly></label>','security')
  const tabs='<div class="profile-section-tabs" role="tablist" aria-label="Profil bölmələri">'+[['people','Şəxsi məlumatlar'],['property','İş məlumatları'],['security','Hesab və təhlükəsizlik']].map(([key,label],i)=>'<button type="button" role="tab" id="profile-tab-'+key+'" data-profile-tab="'+key+'" aria-controls="profile-pane-'+key+'" aria-selected="'+String(i===0)+'" tabindex="'+(i===0?'0':'-1')+'" class="'+(i===0?'active':'soft')+'">'+label+'</button>').join('')+'</div>'
  return hero+hidden+tabs+personal+workplace+account
 }

 function bindProfileTabs(form){
  const tabs=[...form.querySelectorAll('[data-profile-tab]')],panels=[...form.querySelectorAll('[data-profile-tone]')],actions=form.querySelector('.profile-security-actions')
  function select(key,focus=false){for(const b of tabs){const active=b.dataset.profileTab===key;b.setAttribute('aria-selected',String(active));b.tabIndex=active?0:-1;b.classList.toggle('active',active);b.classList.toggle('soft',!active);if(active&&focus)b.focus()}for(const panel of panels)panel.hidden=panel.dataset.profileTone!==key;if(actions)actions.hidden=key!=='security'}
  for(const [i,b] of tabs.entries()){b.onclick=()=>select(b.dataset.profileTab);b.onkeydown=e=>{if(!['ArrowRight','ArrowLeft','Home','End'].includes(e.key))return;e.preventDefault();const n=e.key==='Home'?0:e.key==='End'?tabs.length-1:(i+(e.key==='ArrowRight'?1:-1)+tabs.length)%tabs.length;select(tabs[n].dataset.profileTab,true)}}
  if(tabs.length)select(tabs[0].dataset.profileTab)
 }
 function staffCards(staff,current,btn,descriptions){
  return '<div class="staff-summary"><span>Cəmi: '+staff.length+'</span><span>Aktiv: '+staff.filter(s=>Number(s[4])===1).length+'</span><span>Deaktiv: '+staff.filter(s=>Number(s[4])===0).length+'</span><span>Administrator: '+staff.filter(s=>s[1]==='admin').length+'</span><span>Bloklanmış: '+staff.filter(s=>Number(s[4])===2).length+'</span></div><div class="staff-filter"><label>Əməkdaşı axtar<input data-staff-query placeholder="Ad, soyad, istifadəçi adı, rol" autocomplete="off"></label><label>Hesab statusu<select data-staff-status-filter><option value="">Hamısı</option><option value="1">Aktiv</option><option value="0">Deaktiv</option><option value="2">Bloklanmış</option></select></label></div><p data-staff-empty hidden>Nəticə tapılmadı.</p><div class="staff-grid">'+staff.map(([n,r,g,l,s,c,d,f,last,title,hours],i)=>'<article data-staff-status="'+Number(s)+'"><div class="staff-header"><div><h3>'+esc([f,last].filter(Boolean).join(' ')||l||n)+'</h3><p>'+esc(n)+' · '+esc(title||roleLabel(r))+'</p></div><span class="account-status status-'+Number(s)+'">'+esc(statusLabel(s))+'</span></div><dl><dt>Rol / şablon</dt><dd>'+esc(roleTemplate(r,g.split(',').filter(Boolean)))+'</dd><dt>Fəaliyyətsizlik müddəti</dt><dd>'+esc(hours||24)+' saat</dd><dt>Yaradılıb</dt><dd>'+esc(c||'—')+'</dd><dt>Son giriş</dt><dd>'+esc(d||'—')+'</dd><dt>Sessiya</dt><dd>'+esc(n===current?'Cari sessiya':'Bu kompüterdə açıq deyil')+'</dd></dl><p>'+esc(r==='admin'?'Bütün icazələr':g.split(',').filter(Boolean).map(k=>descriptions[k]||k).join(' · ')||'İcazə verilməyib')+'</p><div class="actions">'+(n===current?btn('profile','Profilim')+btn('change','Şifrəni dəyiş','','soft')+btn('sessionPolicy','Sessiya müddəti',i,'soft')+btn('logout','Cari sessiyanı bitir','','soft'):btn('account','Redaktə et',i)+btn('password','Parolu sıfırla',i,'soft')+(r!=='admin'?btn('grant','İcazələr',i,'soft'):'')+btn('sessionPolicy','Sessiya müddəti',i,'soft')+btn('sessionRevoke','Sessiyanı ləğv et',i,'soft'))+'</div></article>').join('')+'</div>'
 }
 function bindStaffFilter(dialog){
  const search=dialog.querySelector('[data-staff-query]'),filter=dialog.querySelector('[data-staff-status-filter]'),empty=dialog.querySelector('[data-staff-empty]')
  if(!search||!filter||!empty)return
  const update=()=>{const q=search.value.trim().toLocaleLowerCase('az');let total=0;for(const card of dialog.querySelectorAll('[data-staff-status]')){card.hidden=!(card.textContent.toLocaleLowerCase('az').includes(q)&&(!filter.value||card.dataset.staffStatus===filter.value));if(!card.hidden)total++}empty.hidden=total>0}
  search.addEventListener('input',update);filter.addEventListener('change',update)
 }
 function bindAvatar(form,p){
  const file=form.querySelector('[data-avatar-file]'),value=form.querySelector('[name=avatar]'),preview=form.querySelector('[data-avatar-preview]'),error=form.querySelector('[data-avatar-error]'),pick=form.querySelector('[data-avatar-pick]'),clear=form.querySelector('[data-avatar-clear]'),filename=form.querySelector('[data-avatar-name]')
  let seq=0
  const apply=data=>{value.value=data;preview.innerHTML=avatar({...p,avatar:data});clear.disabled=!validAvatar(data)}
  clear.disabled=!validAvatar(value.value);pick.onclick=()=>file.click()
  clear.onclick=()=>{seq++;file.value='';filename.textContent='JPEG, PNG, WebP · maksimum 10 MB';error.textContent='';apply('');form.querySelector('button:not([type=button])').disabled=false}
  file.onchange=async()=>{
   const token=++seq;error.textContent='';const f=file.files?.[0];if(!f)return
   if(!['image/jpeg','image/png','image/webp'].includes(f.type)||f.size>10*1024*1024){error.textContent='JPEG, PNG və ya WebP, maksimum 10 MB seçin.';return}
   const submit=form.querySelector('button:not([type=button])');submit.disabled=true
   try{
    const image=await createImageBitmap(f);if(token!==seq){image.close();return}
    const canvas=document.createElement('canvas');canvas.width=canvas.height=256;const ctx=canvas.getContext('2d');const side=Math.min(image.width,image.height);ctx.fillStyle='#ffffff';ctx.fillRect(0,0,256,256);ctx.drawImage(image,(image.width-side)/2,(image.height-side)/2,side,side,0,0,256,256);image.close()
    const data=canvas.toDataURL('image/jpeg',0.82);if(data.length>160000)throw Error('Şəkil böyükdür')
    if(token===seq){apply(data);filename.textContent=f.name}
   }catch(e){if(token===seq)error.textContent='Şəkil oxuna bilmədi.'}
   finally{if(token===seq)submit.disabled=false}
  }
 }
 const preferenceDefaults={density:"normal",zebra:true,rows:40}
 function normalizePreferences(value){return {density:["compact","normal","comfortable"].includes(value?.density)?value.density:"normal",zebra:typeof value?.zebra==="boolean"?value.zebra:true,rows:[40,45,80,200].includes(Number(value?.rows))?Number(value.rows):40}}
 const preferenceKey=name=>"rahat.table.preferences:"+encodeURIComponent(name)
 function loadPreferences(name){try{return normalizePreferences(JSON.parse(localStorage.getItem(preferenceKey(name))))}catch(_){return {...preferenceDefaults}}}
 function savePreferences(name,value){const clean=normalizePreferences(value);try{localStorage.setItem(preferenceKey(name),JSON.stringify(clean))}catch(_){}return clean}
 function preferenceFields(p){return '<label>Cədvəl sıxlığı<select id="tableDensity">'+[["compact","Yığcam"],["normal","Standart"],["comfortable","Rahat"]].map(([k,t])=>'<option value="'+k+'" '+(p.density===k?'selected':'')+'>'+t+'</option>').join('')+'</select></label><label>Növbəli rənglər<select id="tableZebra"><option value="1" '+(p.zebra?'selected':'')+'>Aktiv</option><option value="0" '+(!p.zebra?'selected':'')+'>Bağlı</option></select></label><label>Standart sətir sayı<select id="defaultRows">'+[40,45,80,200].map(n=>'<option '+(p.rows===n?'selected':'')+'>'+n+'</option>').join('')+'</select></label>'}
 const api={render,hydrateIdentity,newAccountFields,inviteFields,bindStaffFilter,preferenceDefaults,normalizePreferences,loadPreferences,savePreferences,preferenceFields,templates,roleTemplate,permissions,bindPermissions,sessionHours,roleLabel,statusLabel,fullName,validAvatar,avatar,roles,statuses,profileFields,bindProfileTabs,staffCards,bindAvatar}
 if(typeof module==='object'&&module.exports)module.exports=api;else root.settingsCenter=api
})(globalThis)
