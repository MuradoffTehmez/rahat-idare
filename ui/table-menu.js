(function(root){
 'use strict'
 const collator=new Intl.Collator('az',{numeric:true,sensitivity:'base'})
 const compare=(a,b)=>collator.compare(a,b)
 const uiState=new WeakMap()
 const getState=t=>{if(!uiState.has(t))uiState.set(t,{filter:null,columns:new Set()});return uiState.get(t)}
 let closeCurrent=null
 const element=(tag,text='',cls='')=>{const e=document.createElement(tag);e.textContent=text;if(cls)e.className=cls;return e}
 function textOf(cell){
  if(!cell)return ''
  const clone=cell.cloneNode(true)
  clone.querySelectorAll('.credentials,.secret,input,textarea,select,button:not([data-a=u]):not([data-a=d]):not([data-a=p]):not([data-a=t]),[hidden],script,style').forEach(e=>e.remove())
  const action=cell.querySelector('button[data-a=rowinfo]')
  if(action){try{const p=JSON.parse(action.dataset.v)[2];if(p.length===1&&cell.closest?.('table')?.tHead?.rows[0]?.cells[cell.cellIndex]?.textContent.trim()!=='\u018ftrafl\u0131')return String(p[0][1]??'')}catch(_){}}
  return clone.textContent.replace(/\s+/g,' ').trim()
 }
 const searchValue=cell=>String(cell?.dataset?.search??textOf(cell)).trim()
 function rowValues(table,row){
  const headers=Array.from(table.tHead?.rows[0]?.cells||[])
  return Array.from(row.cells).map((cell,index)=>({header:textOf(headers[index]),value:textOf(cell),visible:!cell.hidden&&!headers[index]?.hidden})).filter(x=>x.visible&&x.header&&x.header!=='Ətraflı')
 }
 function selected(row){for(const old of row.parentNode.querySelectorAll('tr[aria-selected=true]'))old.removeAttribute('aria-selected');row.setAttribute('aria-selected','true')}
 const rows=t=>Array.from(t.tBodies).flatMap(b=>Array.from(b.rows))
 const prefix=name=>"rahat.columns:"+encodeURIComponent(name)+":"
 function columnKey(t,name){const headers=Array.from(t.tHead?.rows[0]?.cells||[]);return name&&t.dataset.tableKey&&headers.length?prefix(name)+encodeURIComponent(t.dataset.tableKey)+":"+encodeURIComponent(JSON.stringify(headers.map(h=>h.textContent.trim()))):null}
 function validHidden(value,length){return Array.isArray(value)?[...new Set(value.filter(i=>Number.isInteger(i)&&i>=0&&i<length))].slice(0,Math.max(0,length-1)):[]}
 function restoreColumns(container,name){try{for(const t of container.querySelectorAll("table[data-table-key]")){if(t.closest("form"))continue;const key=columnKey(t,name);if(!key)continue;const headers=Array.from(t.tHead.rows[0].cells),hidden=validHidden(JSON.parse(localStorage.getItem(key)),headers.length);for(const i of hidden){headers[i].hidden=true;for(const row of rows(t))if(row.cells[i])row.cells[i].hidden=true;getState(t).columns.add(i)}}}catch(_){}}
 function saveColumns(t){try{const key=columnKey(t,root.tableContextActions?.currentUser?.());if(!key||t.closest("form"))return;const headers=Array.from(t.tHead.rows[0].cells);localStorage.setItem(key,JSON.stringify(headers.flatMap((h,i)=>h.hidden?[i]:[])))}catch(_){}}
 function resetColumns(name){try{for(const k of Object.keys(localStorage))if(k.startsWith(prefix(name)))localStorage.removeItem(k)}catch(_){}}
 function applyLocalFilters(t){
  const state=getState(t),query=(state.searchText||'').toLocaleLowerCase('az')
  for(const row of rows(t)){const matches=!query||Array.from(row.cells).some(c=>!c.hidden&&textOf(c).toLocaleLowerCase('az').includes(query));row.hidden=!matches||Boolean(state.filter&&textOf(row.cells[state.filter.index])!==state.filter.value)}
  const count=t.closest('.report-table')?.querySelector('.compact-table-count');if(count)count.textContent=rows(t).filter(r=>!r.hidden).length+' / '+rows(t).length+' sətir'
 }
 function mountCompactTable(wrap){
  if(!wrap||wrap.querySelector('.compact-table-tools'))return
  const t=wrap.querySelector('table');if(!t||t.dataset.tableKey)return
  const bar=element('div','','compact-table-tools'),label=element('label','Axtarış'),input=element('input');input.type='search';input.placeholder='Cədvəldə axtar';input.setAttribute('aria-label','Cədvəldə axtar');label.append(input)
  const count=element('span','','compact-table-count');count.setAttribute('aria-live','polite')
  const reset=element('button','Sıfırla','soft'),cols=element('button','Sütunlar','soft');reset.type=cols.type='button'
  input.oninput=()=>{getState(t).searchText=input.value.trim();applyLocalFilters(t)}
  reset.onclick=()=>{input.value='';getState(t).searchText='';getState(t).filter=null;wrap.querySelector('.table-filter-info')?.remove();applyLocalFilters(t)}
  cols.onclick=()=>columns(t,()=>{})
  bar.append(label,count,reset,cols);const scroll=element('div','','compact-table-scroll');scroll.append(t);wrap.append(scroll);wrap.prepend(bar);applyLocalFilters(t)
 }
 function filterTable(t,index,value){
  const state=getState(t);state.filter={index,value};applyLocalFilters(t)
  const wrap=t.closest('.scroll')||t.parentElement
  wrap.querySelector(':scope > .table-filter-info')?.remove()
  const bar=element('div','','table-filter-info')
  bar.append(element('span','Cari səhifə: '+rows(t).filter(r=>!r.hidden).length+' / '+rows(t).length+' sətir'))
  const clear=element('button','Filtri təmizlə','soft');clear.type='button';clear.onclick=()=>{getState(t).filter=null;applyLocalFilters(t);bar.remove()};bar.append(clear)
  wrap.prepend(bar)
 }
 function closeButton(p){
  const button=element('button','\u00d7','dismiss');button.type='button';button.setAttribute('aria-label','Ba\u011fla');button.title='Ba\u011fla';button.onclick=()=>p.close();return button
 }
 function columns(t,close){
  close()
  const p=element('dialog','','inspector table-column-dialog')
  const h=element('h2','G\u00f6r\u00fcn\u0259n s\u00fctunlar');h.id='table-column-heading';p.setAttribute('aria-labelledby',h.id)
  const desc=element('p','G\u00f6st\u0259rm\u0259k ist\u0259diyiniz s\u00fctunlar\u0131 se\u00e7in. M\u0259lumatlar d\u0259yi\u015fmir.','table-column-description')
  const headers=Array.from(t.tHead?.rows[0]?.cells||[])
  const toolbar=element('div','','table-column-toolbar'),count=element('span','','table-column-count');count.setAttribute('aria-live','polite')
  const reset=element('button','Ham\u0131s\u0131n\u0131 g\u00f6st\u0259r','soft');reset.type='button'
  const list=element('div','','table-column-grid'),controls=[]
  function update(){const visible=headers.filter(x=>!x.hidden).length;count.textContent=visible+' / '+headers.length+' s\u00fctun g\u00f6r\u00fcn\u00fcr';reset.disabled=visible===headers.length;for(const input of controls)input.disabled=input.checked&&visible<=1}
  function setVisible(index,visible){headers[index].hidden=!visible;for(const row of rows(t))if(row.cells[index])row.cells[index].hidden=!visible;const hidden=getState(t).columns;if(visible)hidden.delete(index);else hidden.add(index);saveColumns(t)}
  for(const [index,header] of headers.entries()){
   const label=element('label','','table-column-option'),input=element('input');input.type='checkbox';input.checked=!header.hidden;controls.push(input)
   input.onchange=()=>{if(!input.checked&&headers.filter(x=>!x.hidden).length<=1){input.checked=true;return}setVisible(index,input.checked);update()}
   label.append(input,element('span',textOf(header)||('S\u00fctun '+(index+1))));list.append(label)
  }
  reset.onclick=()=>{for(const [index,input] of controls.entries()){input.checked=true;setVisible(index,true)}update()}
  toolbar.append(count,reset);p.append(closeButton(p),h,desc,toolbar,list);update();p.onclose=()=>p.remove()
  document.body.append(p);p.showModal()
 }
 async function copy(value){
  if(!value)return
  try{await navigator.clipboard.writeText(value)}
  catch(_){const t=element('textarea');t.value=value;t.style.position='fixed';t.style.opacity='0';(document.querySelector('dialog[open]:last-of-type')||document.body).append(t);t.select();const ok=document.execCommand('copy');t.remove();if(!ok)throw Error('Kopyalama alınmadı')}
 }
 function safeDetail(t,row,close){
  close()
  const p=element('dialog','','inspector');p.append(closeButton(p),element('h2','Sətir məlumatları'))
  const d=element('dl','','facts')
  for(const {header,value} of rowValues(t,row)){const pair=element('div');pair.append(element('dt',header),element('dd',value||'—'));d.append(pair)}
  p.append(d);p.onclose=()=>p.remove();document.body.append(p);p.showModal()
 }
 function openWorkspaceMenu(e){
  const target=e.target,main=target.closest?.('main'),dialog=target.closest?.('dialog[open]')
  if(!main&&!dialog)return
  if(target.closest('input,textarea,select,[contenteditable=true],.table-context-menu'))return
  const actions=root.tableContextActions||{},panel=element('div','','table-context-menu workspace-context-menu')
  panel.setAttribute('role','menu');panel.setAttribute('aria-label','Proqram əməliyyatları');panel.popover='manual'
  e.preventDefault();closeCurrent?.()
  const parent=dialog||document.body,controller=new AbortController(),on=(o,t,f)=>o.addEventListener(t,f,{capture:true,signal:controller.signal})
  parent.append(panel)
  const observer=new MutationObserver(()=>{if(!target.isConnected||dialog&&!dialog.open)close()})
  function close(){controller.abort();observer.disconnect();panel.remove();if(closeCurrent===close)closeCurrent=null}
  closeCurrent=close;observer.observe(document.body,{childList:true,subtree:true,attributes:true,attributeFilter:['open']})
  function add(label,fn){const b=element('button',label);b.type='button';b.setAttribute('role','menuitem');b.onclick=async()=>{close();try{await fn()}catch(err){actions.notify?.(String(err))}};panel.append(b)}
  panel.append(element('div','Proqram əməliyyatları','table-menu-title'))
  const selected=target.closest('p,h1,h2,h3,h4,dt,dd,li,article>strong,article>span,article>small')
  if(selected&&!selected.closest('.secret,.credentials,[data-private],form,.corporate-auth')&&!selected.querySelector('input,textarea,select,.secret,.credentials,[data-private]')&&selected.textContent.trim())add('Mətni kopyala',async()=>{await copy(selected.textContent.trim());actions.notify?.('Mətn kopyalandı')})
  if(!dialog&&actions.canPageRefresh?.(target))add('Bölməni yenilə',()=>actions.pageRefresh())
  const toggle=main?.querySelector('[data-a="sidebarToggle"]')
  if(toggle&&!dialog)add(toggle.getAttribute('aria-expanded')==='true'?'Menyunu yığ':'Menyunu genişləndir',()=>toggle.click())
  const scales=[90,100,110,120,130],scale=Number(document.documentElement.dataset.scale||100),at=Math.max(0,scales.indexOf(scale))
  const setScale=value=>{document.documentElement.dataset.scale=String(value);localStorage.fontScale=String(value);const field=document.getElementById('fontScale');if(field)field.value=value+'%'}
  if(at<scales.length-1)add('Mətn ölçüsünü artır',()=>setScale(scales[at+1]))
  if(at>0)add('Mətn ölçüsünü azalt',()=>setScale(scales[at-1]))
  if(scale!==100)add('Standart mətn ölçüsü (100%)',()=>setScale(100))
  if(!dialog&&document.fullscreenEnabled&&document.documentElement.requestFullscreen)add(document.fullscreenElement?'Tam ekrandan çıx':'Tam ekran',()=>document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen())
  if(panel.querySelectorAll('button').length===0){close();return}
  panel.showPopover();const rect=panel.getBoundingClientRect(),x=e.clientX||target.getBoundingClientRect().left||0,y=e.clientY||target.getBoundingClientRect().bottom||0
  Object.assign(panel.style,{left:Math.max(8,Math.min(x,innerWidth-rect.width-8))+'px',top:Math.max(8,Math.min(y,innerHeight-rect.height-8))+'px'})
  panel.querySelector('button')?.focus()
  on(document,'pointerdown',ev=>{if(!panel.contains(ev.target))close()})
  on(document,'scroll',ev=>{if(!panel.contains(ev.target))close()})
  on(window,'resize',close)
  on(document,'keydown',ev=>{if(ev.key==='Escape'){ev.preventDefault();ev.stopPropagation();close();return}if(!panel.contains(ev.target))return;const buttons=Array.from(panel.querySelectorAll('button')),i=buttons.indexOf(document.activeElement);if(['ArrowDown','ArrowUp','Home','End'].includes(ev.key)){ev.preventDefault();buttons[ev.key==='Home'?0:ev.key==='End'?buttons.length-1:(i+(ev.key==='ArrowDown'?1:-1)+buttons.length)%buttons.length]?.focus()}if(ev.key==='Tab')close()})
 }
 function openMenu(e){
  const cell=e.target.closest?.('td,th'),table=e.target.closest?.('table')
  if(e.target.closest('input,textarea,select,[contenteditable=true]'))return
  if(!table){openWorkspaceMenu(e);return}
  e.preventDefault();closeCurrent?.()
  const row=cell?.closest('tbody tr')||null,index=cell?.cellIndex??-1,header=table.tHead?.rows[0]?.cells[index],value=cell?.tagName==='TD'?textOf(cell):''
  if(row)selected(row)
  const actions=root.tableContextActions||{}
  const panel=element('div','','table-context-menu');panel.setAttribute('role','menu');panel.setAttribute('aria-label','Cədvəl əməliyyatları');panel.popover='manual'
  const controller=new AbortController(),on=(obj,type,fn)=>obj.addEventListener(type,fn,{capture:true,signal:controller.signal})
  const parent=table.closest('dialog')||document.body
  parent.append(panel)
  const close=()=>{controller.abort();observer.disconnect();panel.remove();if(closeCurrent===close)closeCurrent=null}
  closeCurrent=close
  const observer=new MutationObserver(()=>{if(!table.isConnected||table.closest('dialog:not([open])'))close()})
  observer.observe(document.body,{childList:true,subtree:true,attributes:true,attributeFilter:['open']})
  function add(label,fn){const b=element('button',label);b.type='button';b.setAttribute('role','menuitem');b.onclick=async()=>{close();try{await fn()}catch(err){actions.notify?.(String(err))}};panel.append(b)}
  panel.append(element('div',row?'Seçilmiş sətir':'Cədvəl əməliyyatları','table-menu-title'))
  if(row){
   const detail=Array.from(row.querySelectorAll('button[data-a=rowinfo]')).find(b=>{try{return JSON.parse(b.dataset.v)[2].length>1}catch(_){return false}})
   add('Ətraflı bax',()=>detail?detail.click():safeDetail(table,row,close))
   for(const action of actions.rowActions?.(table,row)||[])add(action.label,action.run)
   if(value)add('Xananı kopyala',async()=>{await copy(value);actions.notify?.('Xana kopyalandı')})
   add('Sətri kopyala',async()=>{await copy(rowValues(table,row).map(x=>x.value).join('\t'));actions.notify?.('Sətir kopyalandı')})
   if(actions.canExport?.(table)&&rowValues(table,row).length)add('Sətri Excel-ə ixrac et',()=>actions.exportRow(table,rowValues(table,row)))
   if(value&&index>=0){add('Bu sütunda filtrlə (cari səhifə)',()=>filterTable(table,index,value));if(actions.canSearch?.(table))add('Bütün qeydlərdə axtar',()=>actions.search(searchValue(cell)))}
  }
  if(header&&index>=0){add('Sırala: A → Z',()=>sortTable(table,index,1));add('Sırala: Z → A',()=>sortTable(table,index,-1))}
  add('Görünən sütunlar…',()=>columns(table,close))
  if(actions.canRefresh?.(table))add('Cədvəli yenilə',()=>actions.refresh(table))
  panel.showPopover()
  const rect=panel.getBoundingClientRect(),x=e.clientX||cell?.getBoundingClientRect().left||0,y=e.clientY||cell?.getBoundingClientRect().bottom||0
  Object.assign(panel.style,{left:Math.max(8,Math.min(x,innerWidth-rect.width-8))+'px',top:Math.max(8,Math.min(y,innerHeight-rect.height-8))+'px'})
  panel.querySelector('button')?.focus()
  on(document,'pointerdown',ev=>{if(!panel.contains(ev.target))close()})
  on(document,'scroll',ev=>{if(!panel.contains(ev.target))close()})
  on(window,'resize',close)
  on(document,'keydown',ev=>{if(ev.key==='Escape'){ev.preventDefault();ev.stopPropagation();close();return}if(!panel.contains(ev.target))return;const buttons=Array.from(panel.querySelectorAll('button')),at=buttons.indexOf(document.activeElement);if(['ArrowDown','ArrowUp','Home','End'].includes(ev.key)){ev.preventDefault();buttons[ev.key==='Home'?0:ev.key==='End'?buttons.length-1:(at+(ev.key==='ArrowDown'?1:-1)+buttons.length)%buttons.length]?.focus()}if(ev.key==='Tab')close()})
 }
 function sortTable(t,index,direction){for(const b of t.tBodies){const list=Array.from(b.rows);list.sort((a,c)=>direction*compare(textOf(a.cells[index]),textOf(c.cells[index])));b.append(...list)}}
 const api={compare,textOf,rowValues,searchValue,restoreColumns,resetColumns,validHidden,mountCompactTable}
 if(typeof module==='object'&&module.exports)module.exports=api
 else{root.tableMenu=api;document.addEventListener('contextmenu',openMenu,true)}
})(globalThis)