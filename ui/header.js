/* Header controls: session-local notices and opt-in username shortcuts only. */
(function(root){
 'use strict'
 const key='rahat.rememberedAccounts',valid=v=>typeof v==='string'&&v.trim().length>0&&v.length<=100
 function accounts(storage){
  try{const raw=JSON.parse(storage.getItem(key)||'[]');return [...new Set((Array.isArray(raw)?raw:[]).filter(valid))].slice(0,5)}catch(_){return []}
 }
 function remember(storage,name,consent){
  if(!valid(name))return
  const list=accounts(storage).filter(v=>v!==name);if(consent)list.unshift(name);try{storage.setItem(key,JSON.stringify(list.slice(0,5)))}catch(_){}
 }
 let notices=[],badge=null,list=null,mark=null
 const node=(tag,value,cls)=>{const el=document.createElement(tag);if(value!==undefined)el.textContent=value;if(cls)el.className=cls;return el}
 function noticeLabel(value){
  const s=typeof value==='string'?value:''
  if(s.startsWith('Saxlandı'))return 'Dəyişiklik yadda saxlanıldı'
  if(s.startsWith('Excel saxlandı'))return 'Excel ixracı tamamlandı'
  if(s.startsWith('Cədvəl yeniləndi'))return 'Cədvəl yeniləndi'
  if(s.startsWith('RFID mənbəyi')||s.startsWith('Excel mənbəyi'))return 'Məlumat mənbəyi yoxlanıldı'
  if(s.startsWith('Avtomatik ehtiyat nüsxə alınmadı'))return 'Ehtiyat nüsxə alınmadı'
  if(s.startsWith('Dəvət kodu kopyalandı'))return 'Dəvət kodu kopyalandı'
  return 'Proqram bildirişi'
 }
 function record(value){const label=noticeLabel(value),category=label.includes('Ehtiyat nüsxə')?'Sistem':label.includes('mənbəyi')||label.includes('Excel')?'Məlumat':label.includes('Dəvət')?'Hesab':'Əməliyyat',severity=label.includes('alınmadı')?'warning':label.includes('tamamlandı')||label.includes('saxlanıldı')?'success':'info';notices.unshift({label,category,severity,time:Date.now(),read:false});notices=notices.slice(0,20);paintNotices()}
 function reset(){notices=[];badge=list=mark=null}
 function paintNotices(){
  const count=notices.filter(x=>!x.read).length
  if(badge){badge.textContent=String(count);badge.hidden=!count}
  if(!list)return
  list.replaceChildren()
  if(!notices.length){const empty=node('div',undefined,'header-empty');empty.append(node('strong','Bildiriş yoxdur'),node('p','Bu sessiyanın bildirişləri burada görünəcək.'));list.append(empty)}
  for(const item of notices){const card=node('div',undefined,'header-notice'+(item.read?'':' unread')),text=node('div');card.dataset.severity=item.severity;text.append(node('small',item.category,'header-notice-category'),node('strong',item.label),node('small',new Date(item.time).toLocaleTimeString('az-AZ',{hour:'2-digit',minute:'2-digit'})));card.append(node('span','', 'notice-dot'),text);list.append(card)}
  if(mark)mark.disabled=!count
 }
 const paths={bell:'M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9 M10 21h4',user:'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z M4 21v-2a8 8 0 0 1 16 0v2',chevron:'M6 9l6 6 6-6',profile:'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z M4 21v-2a8 8 0 0 1 16 0v2',key:'M14 10a4 4 0 1 0-8 0 4 4 0 0 0 8 0z M14 10h8 M19 10v3 M22 10v3',switch:'M3 7h17l-4-4 M20 17H3l4 4',add:'M12 5v14 M5 12h14',exit:'M10 3H4v18h6 M13 12h9 M18 8l4 4-4 4'}
 function icon(k){const ns='http://www.w3.org/2000/svg',svg=document.createElementNS(ns,'svg'),p=document.createElementNS(ns,'path');for(const [a,v] of Object.entries({viewBox:'0 0 24 24',fill:'none',stroke:'currentColor','stroke-width':'1.8','stroke-linecap':'round','stroke-linejoin':'round','aria-hidden':'true'}))svg.setAttribute(a,v);p.setAttribute('d',paths[k]);svg.append(p);return svg}
 function mount(placeholder,{name,fullName,role,avatar,remembered,onProfile,onPassword,onSwitch,onLogout,onError}){
  if(!placeholder)return
  const controls=node('div',undefined,'header-controls'),bell=node('button',undefined,'header-icon-button'),profile=node('button',undefined,'header-profile-button')
  bell.type=profile.type='button';bell.setAttribute('aria-label','Bildirişlər');profile.setAttribute('aria-label','Profil menyusu');bell.append(icon('bell'));badge=node('span','0','header-badge');bell.append(badge)
  const pic=avatar?node('img',undefined,'header-profile-photo'):node('span',undefined,'header-profile-photo header-profile-initials')
  if(avatar){pic.src=avatar;pic.alt=''}else pic.textContent=(fullName||name).split(/\s+/).slice(0,2).map(x=>x[0]?.toLocaleUpperCase('az')).join('')||'?'
  const ident=node('span',undefined,'header-profile-copy');ident.append(node('strong',fullName||name),node('small',role));profile.append(pic,ident,icon('chevron'));controls.append(bell,profile)
  function popover(button,cls,label){const p=node('div',undefined,'header-popover '+cls);p.popover='auto';p.setAttribute('role','region');p.setAttribute('aria-label',label);button.setAttribute('aria-expanded','false');button.setAttribute('aria-haspopup','true');button.onclick=()=>{if(p.matches(':popover-open')){p.hidePopover();return}p.showPopover();const br=button.getBoundingClientRect(),pr=p.getBoundingClientRect();p.style.left=Math.max(8,Math.min(br.right-pr.width,innerWidth-pr.width-8))+'px';p.style.top=Math.min(br.bottom+9,Math.max(8,innerHeight-pr.height-8))+'px'};p.addEventListener('toggle',()=>button.setAttribute('aria-expanded',String(p.matches(':popover-open'))));controls.append(p);return p}
  const np=popover(bell,'header-notifications','Bildirişlər'),pp=popover(profile,'header-account-menu','Hesab menyusu')
  const nh=node('div',undefined,'header-popover-heading');nh.append(node('h3','Bildirişlər'));mark=node('button','Hamısını oxunmuş et','soft');mark.type='button';mark.onclick=()=>{for(const n of notices)n.read=true;paintNotices()};nh.append(mark);list=node('div',undefined,'header-notice-list');np.append(nh,list)
  const ph=node('div',undefined,'header-account-summary');ph.append(node('strong',fullName||name),node('small',name+' · '+role),node('span','Cari hesab','settings-badge'));pp.append(ph)
  function action(label,k,fn){const b=node('button',undefined,'header-menu-action');b.type='button';b.dataset.icon=k;b.append(icon(k),node('span',label));b.onclick=async()=>{pp.hidePopover();try{await fn()}catch(e){onError?.(e)}};return b}
  pp.append(action('Profilim','profile',onProfile),action('Şifrəni dəyiş','key',onPassword))
  const group=node('div',undefined,'header-account-group');group.append(node('small','BU KOMPÜTERDƏKİ HESABLAR'),node('p','Hesabı seçin. Giriş üçün şifrə yenidən tələb olunur.','header-account-note'))
  for(const account of remembered.filter(v=>v!==name))group.append(action(account,'user',()=>onSwitch(account,'switch')))
  group.append(action('Hesab dəyiş','switch',()=>onSwitch('','switch')),action('Hesab əlavə et','add',()=>onSwitch('','add')));pp.append(group,action('Çıxış et','exit',onLogout))
  placeholder.replaceWith(controls);paintNotices()
 }
 const api={accounts,remember,noticeLabel,record,reset,mount}
 if(typeof module==='object'&&module.exports)module.exports=api;else root.headerUi=api
})(globalThis)
