(function(root){
 const esc=v=>String(v??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;').replaceAll('>','&gt;')
 const roleLabel=r=>({admin:'Administrator',operator:'Operator',reviewer:'Baxış istifadəçisi'})[r]||'Naməlum'
 const statusLabel=s=>({0:'Deaktiv',1:'Aktiv',2:'Bloklanmış'})[Number(s)]||'Naməlum'
 const fullName=p=>[p?.first,p?.last].filter(Boolean).join(' ')||p?.display||p?.username||''
 const validAvatar=value=>typeof value==='string'&&value.length<=160000&&/^data:image\/jpeg;base64,\/9j\/[A-Za-z0-9+/=]+$/.test(value)
 const avatar=p=>validAvatar(p?.avatar)?'<img class="profile-avatar" alt="Profil şəkli" src="'+esc(p.avatar)+'">':'<span class="profile-avatar profile-initials" aria-label="Profil şəkli yoxdur">'+esc(fullName(p).split(/\s+/).slice(0,2).map(x=>x[0]?.toLocaleUpperCase('az')).join('')||'?')+'</span>'
 const roles=(current='reviewer')=>'<label>Rol<select name="role">'+['reviewer','operator','admin'].map(r=>'<option value="'+r+'" '+(current===r?'selected':'')+'>'+roleLabel(r)+'</option>').join('')+'</select></label>'
 const statuses=current=>'<label>Hesab statusu<select name="status">'+[1,0,2].map(s=>'<option value="'+s+'" '+(Number(current)===s?'selected':'')+'>'+statusLabel(s)+'</option>').join('')+'</select></label>'
 function render(c){
  const tile=(label,icon,desc,body)=>body?'<article class="settings-tile"><div class="settings-tile-heading"><span class="settings-symbol" aria-hidden="true">'+icon+'</span><div><h3>'+label+'</h3><p>'+desc+'</p></div></div><div class="actions">'+body+'</div></article>':''
  return '<div class="settings-center"><div class="settings-hero"><div><small>RAHAT İDARƏ · İDARƏETMƏ MƏRKƏZİ</small><h2>Ayarlar</h2><p>Hesab, görünüş və sistem idarəetməsi bir yerdə.</p></div><span class="settings-badge">● Oflayn</span></div>'+
   '<div class="settings-identity"><span class="profile-avatar profile-initials" data-settings-avatar aria-label="Profil şəkli yoxdur">?</span><div><small>CARİ İSTİFADƏÇİ</small><h3 data-settings-name></h3><p data-settings-title></p><span class="settings-badge" data-settings-role></span></div><div class="actions">'+c.btn('profile','Profilim')+c.btn('change','Şifrəni dəyiş','','soft')+'</div></div>'+
   '<label class="settings-search">Ayarları axtar<input id="settingsSearch" placeholder="Məsələn, istifadəçi, tema, RFID…" autocomplete="off"></label><div class="settings-dashboard">'+
   tile('İstifadəçilər və rollar','01','Əməkdaş hesabları, status və idarəetmə.',c.admin?c.btn('staff','İstifadəçilər')+c.btn('user','Əməkdaş əlavə et')+c.btn('addAdmin','Administrator əlavə et','','soft'):c.btn('profile','Öz profilimi redaktə et'))+
   tile('Görünüş','02','Mövzu, şrift və vizual seçimlər.',c.appearance)+
   tile('Ehtiyat nüsxə','03','Yerli bazanın təhlükəsiz saxlanması.',c.backup)+
   tile('Məlumat paketi','04','Şifrəli məlumat köçürməsi.',c.transfer)+
   tile('RFID və inteqrasiya','05','Yerli Excel reyestrinin vəziyyəti.',c.rfid)+
   tile('Sistem və dəstək','06','Versiya, müəllif və texniki dəstək.',c.btn('nav','Proqram haqqında','about','soft')+(c.audit?c.btn('nav','Audit','h','soft'):''))+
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
 function profileFields(p,admin){
  const input=(key,label,value,max,readOnly=false)=>'<label>'+label+'<input name="'+key+'" value="'+esc(value)+'" maxlength="'+max+'" '+(readOnly?'readonly':'')+'></label>'
  return '<div class="profile-editor"><div data-avatar-preview>'+avatar(p)+'</div><div><h3>'+esc(fullName(p))+'</h3><p>'+esc(roleLabel(p.role))+' · '+esc(p.username)+'</p><div class="profile-photo-actions"><input type="file" accept="image/jpeg,image/png,image/webp" data-avatar-file hidden><button type="button" data-avatar-pick>Şəkil seç</button><button type="button" data-avatar-clear class="soft">Şəkli sil</button></div><small class="profile-photo-note" data-avatar-name>JPEG, PNG, WebP · maksimum 10 MB</small><p class="error" data-avatar-error role="status"></p></div></div>'+
   '<input type="hidden" name="avatar" value="'+esc(p.avatar||'')+'">'+input('first','Ad',p.first,100)+input('last','Soyad',p.last,100)+input('title','Vəzifə',p.title,160,!admin)+'<p>İstifadəçi adı və sistem rolu dəyişdirilmir.</p>'
 }
 function staffCards(staff,current,btn,descriptions){
  return '<div class="staff-summary"><span>Cəmi: '+staff.length+'</span><span>Aktiv: '+staff.filter(s=>Number(s[4])===1).length+'</span><span>Administrator: '+staff.filter(s=>s[1]==='admin').length+'</span><span>Bloklanmış: '+staff.filter(s=>Number(s[4])===2).length+'</span></div><div class="staff-grid">'+staff.map(([n,r,g,l,s,c,d,f,last,title],i)=>'<article><div class="staff-header"><div><h3>'+esc([f,last].filter(Boolean).join(' ')||l||n)+'</h3><p>'+esc(n)+' · '+esc(title||roleLabel(r))+'</p></div><span class="account-status status-'+Number(s)+'">'+esc(statusLabel(s))+'</span></div><dl><dt>Rol</dt><dd>'+esc(roleLabel(r))+'</dd><dt>Yaradılıb</dt><dd>'+esc(c||'—')+'</dd><dt>Son giriş</dt><dd>'+esc(d||'—')+'</dd></dl><p>'+esc(r==='admin'?'Bütün icazələr':g.split(',').filter(Boolean).map(k=>descriptions[k]||k).join(' · ')||'İcazə verilməyib')+'</p><div class="actions">'+(n===current?btn('profile','Profilim'):btn('account','Redaktə et',i)+btn('password','Parolu sıfırla',i,'soft')+(r!=='admin'?btn('grant','İcazələr',i,'soft'):''))+'</div></article>').join('')+'</div>'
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
 const api={render,hydrateIdentity,roleLabel,statusLabel,fullName,validAvatar,avatar,roles,statuses,profileFields,staffCards,bindAvatar}
 if(typeof module==='object'&&module.exports)module.exports=api;else root.settingsCenter=api
})(globalThis)
