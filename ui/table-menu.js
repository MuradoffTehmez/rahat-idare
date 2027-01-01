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
 function filterTable(t,index,value){
  const state=getState(t);state.filter={index,value}
  for(const r of rows(t))r.hidden=textOf(r.cells[index])!==value
  const wrap=t.closest('.scroll')||t.parentElement
  wrap.querySelector(':scope > .table-filter-info')?.remove()
  const bar=element('div','','table-filter-info')
  bar.append(element('span','Cari səhifə: '+rows(t).filter(r=>!r.hidden).length+' / '+rows(t).length+' sətir'))
  const clear=element('button','Filtri təmizlə','soft');clear.type='button';clear.onclick=()=>{getState(t).filter=null;for(const r of rows(t))r.hidden=false;bar.remove()};bar.append(clear)
  wrap.prepend(bar)
 }
 function columns(t,close){
  close()
  const p=element('dialog','','inspector table-column-dialog')
  const h=element('h2','Görünən sütunlar'),desc=element('p','Yalnız cari cədvəlin ekran görünüşünü dəyişir; məlumat saxlanılır.')
  p.append(h,desc)
  const headers=Array.from(t.tHead?.rows[0]?.cells||[])
  for(const [index,header] of headers.entries()){
   const label=element('label','','permit'),input=element('input');input.type='checkbox';input.checked=!header.hidden
   input.onchange=()=>{if(!input.checked&&headers.filter(x=>!x.hidden).length<=1){input.checked=true;return}header.hidden=!input.checked;for(const row of rows(t))if(row.cells[index])row.cells[index].hidden=!input.checked;const hidden=getState(t).columns;if(input.checked)hidden.delete(index);else hidden.add(index)}
   label.append(input,element('span',textOf(header)));p.append(label)
  }
  const done=element('button','Bağla','soft');done.type='button';done.onclick=()=>p.close();p.append(done);p.onclose=()=>p.remove()
  document.body.append(p);p.showModal()
 }
 async function copy(value){
  if(!value)return
  try{await navigator.clipboard.writeText(value)}
  catch(_){const t=element('textarea');t.value=value;t.style.position='fixed';t.style.opacity='0';(document.querySelector('dialog[open]:last-of-type')||document.body).append(t);t.select();const ok=document.execCommand('copy');t.remove();if(!ok)throw Error('Kopyalama alınmadı')}
 }
 function safeDetail(t,row,close){
  close()
  const p=element('dialog','','inspector');p.append(element('h2','Sətir məlumatları'))
  const d=element('dl','','facts')
  for(const {header,value} of rowValues(t,row)){const pair=element('div');pair.append(element('dt',header),element('dd',value||'—'));d.append(pair)}
  p.append(d);const end=element('button','Bağla','soft');end.type='button';end.onclick=()=>p.close();p.append(end);p.onclose=()=>p.remove();document.body.append(p);p.showModal()
 }
 function openMenu(e){
  const cell=e.target.closest?.('td,th'),table=e.target.closest?.('table')
  if(!table||e.target.closest('input,textarea,select,[contenteditable=true]'))return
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
 const api={compare,textOf,rowValues,searchValue}
 if(typeof module==='object'&&module.exports)module.exports=api
 else{root.tableMenu=api;document.addEventListener('contextmenu',openMenu,true)}
})(globalThis)