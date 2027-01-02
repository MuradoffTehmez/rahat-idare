(function(root){
 'use strict'
 const date=value=>typeof value==='string'&&/^\d{8}$/.test(value)?value.slice(6,8)+'.'+value.slice(4,6)+'.'+value.slice(0,4):'-'
 const size=value=>Number.isFinite(value)&&value>0?(value/1048576).toLocaleString('az-AZ',{minimumFractionDigits:2,maximumFractionDigits:2})+' MB':'-'
 function mount(container,m,error=''){
  const doc=container.ownerDocument
  const el=(tag,cls='',value=null)=>{const n=doc.createElement(tag);if(cls)n.className=cls;if(value!==null)n.textContent=String(value??'-');return n}
  const button=(key,title)=>{const b=el('button','soft',title+' ↗');b.type='button';b.dataset.a='productLink';b.dataset.v=key;return b}
  const rows=values=>{const dl=el('dl','about-fields');for(const [key,value] of values){const row=el('div');row.append(el('dt','',key),el('dd','',value??'-'));dl.append(row)}return dl}
  const links=(buttons,cls='about-links')=>{const div=el('div',cls);for(const [key,title] of buttons)div.append(button(key,title));return div}
  const card=(heading,children)=>{const a=el('article');a.append(el('h3','',heading),...children);return a}
  if(!m){const a=el('article','about-loading');a.setAttribute('role','status');a.append(el('h2','','Proqram haqqında'),el('p','',error||'Məhsul məlumatları yüklənir…'));if(error){const b=el('button','','Yenidən yoxla');b.type='button';b.dataset.a='aboutReload';a.append(b)}container.replaceChildren(a);return}
  const page=el('div','about-page'),hero=el('article','about-hero'),img=el('img','brand'),header=el('div'),badges=el('div','about-badges');img.src='brand.png';img.alt='Cahan İnşaat';badges.append(el('span','','v'+String(m.version??'-')),el('span','',String(m.platform??'-')+' · '+String(m.architecture??'-')),el('span','',m.database||'Lokal baza'));header.append(el('div','about-eyebrow','RƏQƏMSAL İDARƏETMƏ SİSTEMİ'),el('h1','',m.name??'-'),el('p','',m.description??'-'),badges);hero.append(img,header)
  const grid=el('div','about-grid')
  grid.append(card('Məhsul məlumatları',[rows([['Proqramın adı',m.name],['Cari versiya',m.version],['Məhsul identifikatoru',m.identifier],['Naşir',m.publisher],['Müəllif',m.author],['Departament',m.department],['Lisenziya',m.license],['Platforma',String(m.platform??'-')+' · '+String(m.architecture??'-')],['Texnologiyalar',m.stack]]),el('p','about-note','Məlumat bazası: '+String(m.database||'Lokal baza')+'.')]),
   card('Quraşdırma və sistem',[rows([['Vəziyyət',m.installed?'Quraşdırılıb':'Yerli inkişaf yığımı'],['İcra faylı',m.exe_name],['Proqramın real ölçüsü',size(m.size_bytes)],['Quraşdırılma tarixi',m.installed?date(m.install_date):'Quraşdırılmayıb'],['Qeydiyyat versiyası',m.installed?m.registered_version:'Sınaq yığımı'],['Qeydiyyatlı istifadəçi',m.installed?m.registered_owner:'Quraşdırma qeydi yoxdur'],['Qeyd şirkəti',m.installed?m.registered_company:'Quraşdırma qeydi yoxdur'],['İcra qovluğu',m.location],['Quraşdırma mənbəyi',m.installed?m.install_source:'Birbaşa EXE'],['Cari giriş',m.session_user],['Son giriş',m.session_login]]),el('p','about-note','Ölçü yalnız proqram fayllarını əhatə edir. Yerli baza, PDF sənədlər və Setup arxivi daxil deyil.')]),
   card('Şirkət əlaqələri və texniki dəstək',[rows([['Müəllif və proqramçı',m.author],['Texniki dəstək',m.department],['Şirkətin çağrı nömrəsi',m.primary_phone],['İnşaat ofisi / WhatsApp',m.secondary_phone],['Rəsmi sayt',m.company_website]]),links([['company','Rəsmi sayt'],['issues','Texniki müraciət'],['wiki','İstifadə təlimatı']],'about-links about-support-links')]),
   card('Resurslar və yenilənmələr',[el('p','','Rəsmi mənbə, sənədlər və versiya tarixçəsi.'),links([['repository','GitHub layihəsi'],['releases','Versiya tarixçəsi'],['wiki','Sənədləşdirmə'],['license','Lisenziya']]),el('p','about-note','Keçidlər yalnız istifadəçi seçdikdə standart brauzerdə açılır.')]))
  page.append(hero,grid);container.replaceChildren(page)
 }
 const api={mount,date,size}
 if(typeof module==='object'&&module.exports)module.exports=api;else root.productAbout=api
})(globalThis);
