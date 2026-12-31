// Native select remains the source of truth, including form values and labels.
function selectMenu(target){
 const panel=document.createElement('div')
 panel.className='chooser'
 panel.popover='auto'
 const filter=document.createElement('input')
 filter.placeholder='Axtar…'
 filter.setAttribute('aria-label','Seçimlərdə axtar')
 const list=document.createElement('div')
 list.setAttribute('role','listbox')
 panel.append(filter,list)
 ;(target.closest('dialog')||document.body).append(panel)
 const rect=target.getBoundingClientRect(),width=Math.min(innerWidth-24,Math.max(220,rect.width))
 panel.style.width=width+'px'
 panel.style.left=Math.max(12,Math.min(innerWidth-width-12,rect.left))+'px'
 if(innerHeight-rect.bottom<265)panel.style.bottom=(innerHeight-rect.top+4)+'px'
 else panel.style.top=(rect.bottom+4)+'px'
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
 panel.hidePopover()
 target.focus({preventScroll:true})
 target.dispatchEvent(new Event('change',{bubbles:true}))
 }
 list.append(b)
 }
 }
 filter.oninput=fill
 panel.onkeydown=e=>{
 if(e.key==='Enter'&&e.target===filter){e.preventDefault();list.firstChild?.click()}
 if(e.key==='ArrowDown'||e.key==='ArrowUp'){
 e.preventDefault()
 let b=e.target===filter?list.firstChild:e.key==='ArrowDown'?e.target.nextSibling:e.target.previousSibling
 ;(b||filter).focus()
 }
 }
 panel.ontoggle=e=>{if(e.newState==='closed')panel.remove()}
 fill();panel.showPopover();filter.focus()
}
document.addEventListener('mousedown',e=>{
 if(e.target.tagName==='SELECT'&&e.button===0&&'showPopover' in HTMLElement.prototype){
 e.preventDefault();selectMenu(e.target)
 }
})
document.addEventListener('keydown',e=>{
 if(e.target.tagName==='SELECT'&&['Enter',' '].includes(e.key)&&'showPopover' in HTMLElement.prototype){
 e.preventDefault();selectMenu(e.target)
 }
})
document.addEventListener('click',e=>{
 let tr=e.target.closest('tbody tr')
 if(!tr)return
 for(let selected of tr.parentNode.querySelectorAll('tr[aria-selected=true]'))selected.removeAttribute('aria-selected')
 tr.setAttribute('aria-selected','true')
})
