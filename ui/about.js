(function(root){
 'use strict'
 const esc=value=>String(value??'—').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'","&#39;")
 const date=value=>typeof value==='string'&&/^\d{8}$/.test(value)?value.slice(6,8)+'.'+value.slice(4,6)+'.'+value.slice(0,4):'—'
 const size=value=>Number.isFinite(value)&&value>0?(value/1048576).toLocaleString('az-AZ',{minimumFractionDigits:2,maximumFractionDigits:2})+' MB':'—'
 const rows=values=>'<dl class="about-fields">'+values.map(([key,value])=>'<div><dt>'+esc(key)+'</dt><dd>'+esc(value)+'</dd></div>').join('')+'</dl>'
 const button=(key,title)=>'<button type="button" class="soft" data-a="productLink" data-v="'+key+'">'+title+' ↗</button>'
 function render(m,error=''){
  if(!m)return '<article class="about-loading" role="status"><h2>Proqram haqqında</h2><p>'+esc(error||'Məhsul məlumatları yüklənir…')+'</p>'+(error?'<button type="button" data-a="aboutReload">Yenidən yoxla</button>':'')+'</article>'
  return '<div class="about-page"><article class="about-hero"><img class="brand" src="brand.png" alt="Cahan İnşaat"><div><div class="about-eyebrow">RƏQƏMSAL İDARƏETMƏ SİSTEMİ</div><h1>'+esc(m.name)+'</h1><p>'+esc(m.description)+'</p><div class="about-badges"><span>v'+esc(m.version)+'</span><span>'+esc(m.platform)+' · '+esc(m.architecture)+'</span><span>'+esc(m.database||'Lokal baza')+'</span></div></div></article>'+
  '<div class="about-grid"><article><h3>Məhsul məlumatları</h3>'+rows([['Proqramın adı',m.name],['Cari versiya',m.version],['Məhsul identifikatoru',m.identifier],['Naşir',m.publisher],['Müəllif',m.author],['Departament',m.department],['Lisenziya',m.license],['Platforma',m.platform+' · '+m.architecture],['Texnologiyalar',m.stack]])+'<p class="about-note">Məlumat bazası: '+esc(m.database||'Lokal baza')+'.</p></article>'+
  '<article><h3>Quraşdırma və sistem</h3>'+rows([['Vəziyyət',m.installed?'Quraşdırılıb':'Yerli inkişaf yığımı'],['İcra faylı',m.exe_name],['Proqramın real ölçüsü',size(m.size_bytes)],['Quraşdırılma tarixi',m.installed?date(m.install_date):'Quraşdırılmayıb'],['Qeydiyyat versiyası',m.installed?m.registered_version:'Sınaq yığımı'],['Qeydiyyatlı istifadəçi',m.installed?m.registered_owner:'Quraşdırma qeydi yoxdur'],['Qeyd şirkəti',m.installed?m.registered_company:'Quraşdırma qeydi yoxdur'],['İcra qovluğu',m.location],['Quraşdırma mənbəyi',m.installed?m.install_source:'Birbaşa EXE'],['Cari giriş',m.session_user],['Son giriş',m.session_login]])+'<p class="about-note">Ölçü yalnız proqram fayllarını əhatə edir. Yerli baza, PDF sənədlər və Setup arxivi daxil deyil.</p></article>'+
  '<article><h3>Şirkət əlaqələri və texniki dəstək</h3>'+rows([['Müəllif və proqramçı',m.author],['Texniki dəstək',m.department],['Şirkətin çağrı nömrəsi',m.primary_phone],['İnşaat ofisi / WhatsApp',m.secondary_phone],['Rəsmi sayt',m.company_website]])+'<div class="about-links about-support-links">'+button('company','Rəsmi sayt')+button('issues','Texniki müraciət')+button('wiki','İstifadə təlimatı')+'</div></article>'+
  '<article><h3>Resurslar və yenilənmələr</h3><p>Rəsmi mənbə, sənədlər və versiya tarixçəsi.</p><div class="about-links">'+button('repository','GitHub layihəsi')+button('releases','Versiya tarixçəsi')+button('wiki','Sənədləşdirmə')+button('license','Lisenziya')+'</div><p class="about-note">Keçidlər yalnız istifadəçi seçdikdə standart brauzerdə açılır.</p></article></div></div>'
 }
 const api={render,date,size}
 if(typeof module==='object'&&module.exports)module.exports=api;else root.productAbout=api
})(globalThis);
