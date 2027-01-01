// Native select remains the source of truth, including form values and labels.
function selectMenu(target){
 const panel=document.createElement('div')
 panel.className='chooser'
 panel.popover='manual'
 const filter=document.createElement('input')
 filter.placeholder='Axtar…'
 filter.setAttribute('aria-label','Seçimlərdə axtar')
 const list=document.createElement('div')
 list.setAttribute('role','listbox')
 panel.append(filter,list)
 ;(target.closest('dialog')||document.body).append(panel)
 const controller=new AbortController()
 const on=(obj,type,fn)=>obj.addEventListener(type,fn,{capture:true,signal:controller.signal})
 const observer=new MutationObserver(()=>{if(!target.isConnected||panel.closest('dialog:not([open])'))close()})
 function close(restore=false){
  controller.abort();observer.disconnect();panel.remove();closeMenu=null
  target.setAttribute('aria-expanded','false')
  if(restore)target.focus({preventScroll:true})
 }
 closeMenu=close
 function place(e){
  if(e&&panel.contains(e.target))return
  const r=target.getBoundingClientRect(),w=Math.min(innerWidth-24,Math.max(240,r.width))
  if(r.bottom<0||r.top>innerHeight)return close()
  const above=r.top>innerHeight-r.bottom&&innerHeight-r.bottom<300
  Object.assign(panel.style,{width:w+'px',left:Math.max(12,Math.min(innerWidth-w-12,r.left))+'px',
   top:above?'auto':r.bottom+4+'px',bottom:above?innerHeight-r.top+4+'px':'auto',
   maxHeight:Math.min(320,(above?r.top:innerHeight-r.bottom)-16)+'px'})
 }
 on(document,'pointerdown',e=>{if(!panel.contains(e.target)&&e.target!==target)close()})
 on(document,'scroll',place);on(window,'resize',()=>place())
 on(window,'blur',e=>{if(e.target===window)close()})
 observer.observe(document.body,{childList:true,subtree:true,attributes:true,attributeFilter:['open']})
 function fill(){
 list.replaceChildren()
 for(let item of target.options){
 if(item.disabled||!item.text.toLocaleLowerCase('az').includes(filter.value.toLocaleLowerCase('az')))continue
 let b=document.createElement('button')
 b.type='button'
 b.setAttribute('role','option')
 b.setAttribute('aria-selected',item.selected)
 b.textContent=item.text
 b.onclick=()=>{
 target.selectedIndex=item.index
 close(true)
 target.dispatchEvent(new Event('change',{bubbles:true}))
 }
 list.append(b)
 }
 }
 filter.oninput=()=>{fill();if(!list.children.length)list.textContent='Nəticə yoxdur'}
 panel.onkeydown=e=>{
 if(e.key==='Escape'||e.key==='Tab'){e.stopPropagation();if(e.key==='Escape')e.preventDefault();close(true);return}
 if(e.key==='Enter'&&e.target===filter){e.preventDefault();list.firstElementChild?.click()}
 if(e.key==='ArrowDown'||e.key==='ArrowUp'){
 e.preventDefault()
 let b=e.target===filter?(e.key==='ArrowUp'?list.lastElementChild:list.firstElementChild):e.key==='ArrowDown'?e.target.nextSibling:e.target.previousSibling
 ;(b||filter).focus()
 }
 }
 target.setAttribute('aria-expanded','true')
 fill();place();panel.showPopover();filter.focus({preventScroll:true})
 list.querySelector('[aria-selected=true]')?.scrollIntoView({block:'nearest'})
}
function enhanced(e){
 return e.target.matches('select:enabled:not([multiple])')&&'showPopover' in HTMLElement.prototype
}
document.addEventListener('mousedown',e=>{
 if(enhanced(e)&&e.button===0)e.preventDefault()
},true)
document.addEventListener('click',e=>{
 if(enhanced(e)&&e.button===0){
  e.preventDefault()
  if(closeMenu)closeMenu(true)
  else selectMenu(e.target)
 }
})
document.addEventListener('keydown',e=>{
 if(enhanced(e)&&['Enter',' ','ArrowDown','ArrowUp'].includes(e.key)){
  e.preventDefault();closeMenu?.();selectMenu(e.target)
 }
})
document.addEventListener('click',e=>{
 let tr=e.target.closest('tbody tr')
 if(!tr)return
 for(let selected of tr.parentNode.querySelectorAll('tr[aria-selected=true]'))selected.removeAttribute('aria-selected')
 tr.setAttribute('aria-selected','true')
})
let closeMenu

// Ctrl+A selects the active editor or clicked data value, never the whole application.
const selectionScope='td,th,dd,dt,p,li,h1,h2,h3,h4,pre,code'
let lastSelectionTarget=null
function selectableValue(node){
 const el=node?.nodeType===3?node.parentElement:node
 if(!el?.closest||el.closest('button,a,select,input,textarea,[role=button]'))return null
 return el.closest(selectionScope)
}
document.addEventListener('pointerdown',e=>{
 lastSelectionTarget=selectableValue(e.target)
},true)
function scopedSelectAll(e){
 if(e.key?.toLowerCase()!=='a'||!(e.ctrlKey||e.metaKey)||e.altKey||e.shiftKey)return
 const active=document.activeElement
 if(active?.matches('input,textarea'))return
 e.preventDefault()
 const sel=window.getSelection()
 if(!sel)return
 const editor=active?.isContentEditable?active.closest('[contenteditable]:not([contenteditable=false])'):null
 const focused=active?.closest('button,a,select,[role=button]')
 const scope=editor||(!focused&&(lastSelectionTarget?.isConnected?lastSelectionTarget:selectableValue(sel.anchorNode)))
 if(!scope||!scope.isConnected)return
 const range=document.createRange()
 range.selectNodeContents(scope)
 sel.removeAllRanges()
 sel.addRange(range)
}
document.addEventListener('keydown',scopedSelectAll,true)
// Keep native editing actions inside real text editors. A browser context menu
// on the application shell would otherwise bypass the scoped Select All handler.
function scopedContextMenu(e){
 const target=e.target
 if(target?.closest('textarea,input:not([type=checkbox]):not([type=radio]):not([type=button]):not([type=submit])')||target?.isContentEditable)return
 e.preventDefault()
}
document.addEventListener('contextmenu',scopedContextMenu,true)
// Native app commands and drag selection can bypass keydown and contextmenu.
// Enforce a single selectable value even on a browser-originated selection.
function enforceSingleSelection(){
 const sel=window.getSelection()
 if(!sel||sel.isCollapsed||!sel.anchorNode||!sel.focusNode)return
 function selectionOwner(node){
  const el=node.nodeType===3?node.parentElement:node
  if(el?.isContentEditable)return el.closest('[contenteditable]:not([contenteditable=false])')
  return selectableValue(el)
 }
 const from=selectionOwner(sel.anchorNode),to=selectionOwner(sel.focusNode)
 if(!from||from!==to)sel.removeAllRanges()
}
document.addEventListener('selectionchange',enforceSingleSelection)