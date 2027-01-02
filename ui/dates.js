const azDate = (() => {
 const locale = 'az-AZ', zone = 'Asia/Baku'
 const clock = new Intl.DateTimeFormat(locale,{timeZone:zone,year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',second:'2-digit',hourCycle:'h23'})
 const pad = value => String(value).padStart(2,'0')
 const parts = date => Object.fromEntries(clock.formatToParts(date).map(part=>[part.type,part.value]))
 const utc = (year,month,day) => {
  const date = new Date(0)
  date.setUTCFullYear(year,month-1,day)
  return date
 }
 // WebView2 can fall back to English or numeric month names when locale data is unavailable.
 const months = ['yanvar','fevral','mart','aprel','may','iyun','iyul','avqust','sentyabr','oktyabr','noyabr','dekabr']
 const weekdays = ['B.e.','Ç.a.','Çər.','C.a.','Cümə','Şən.','Baz.']
 const iso = (year,month,day) => String(year).padStart(4,'0')+'-'+pad(month)+(day==null?'':'-'+pad(day))
 function parse(value,monthOnly=false){
  const text = String(value??'').trim()
  const a = text.match(monthOnly?/^(\d{2})\.(\d{4})$/:/^(\d{2})\.(\d{2})\.(\d{4})$/)
  const b = text.match(monthOnly?/^(\d{4})-(\d{2})$/:/^(\d{4})-(\d{2})-(\d{2})$/)
  if(!a&&!b)return ''
  const [y,m,d] = (b?b.slice(1):a.slice(1).reverse()).map(Number)
  if(y<1||m<1||m>12)return ''
  if(monthOnly)return iso(y,m)
  const date = utc(y,m,d)
  return date.getUTCMonth()===m-1&&date.getUTCDate()===d?iso(y,m,d):''
 }
 function display(value){
  const text=String(value??'')
  const date=parse(text.slice(0,10))
  if(date&&(/^\d{4}-\d{2}-\d{2}$/.test(text)||parse(text.slice(0,10))&&/[ T]\d{2}:\d{2}/.test(text))){
   return date.split('-').reverse().join('.')+(text.length>10?' '+text.slice(11,16):'')
  }
  return parse(text,true)?text.split('-').reverse().join('.'):text
 }
 function timestamp(value){
  if(!value)return '—'
  if(!/^\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}/.test(value))return display(value)
  const source=value.replace(' ','T')
  const date=new Date(/Z$|[+-]\d{2}:?\d{2}$/.test(source)?source:source+'Z')
  if(!Number.isFinite(+date))return display(value)
  const {day,month,year,hour,minute}=parts(date)
  return day+'.'+month+'.'+year+' '+hour+':'+minute
 }
 function timestampSeconds(value){
  if(!value)return '—';const source=String(value).replace(' ','T');
  const date=new Date(/Z$|[+-]\d{2}:?\d{2}$/.test(source)?source:source+'Z');
  if(!Number.isFinite(+date))return timestamp(value);
  const {day,month,year,hour,minute,second}=parts(date);return day+'.'+month+'.'+year+' '+hour+':'+minute+':'+second
 }
 function epoch(seconds){const date=new Date(Number(seconds)*1000);return Number.isFinite(+date)?timestampSeconds(date.toISOString()):'—'}
 function today(){
  const {year,month,day}=parts(new Date())
  return year+'-'+month+'-'+day
 }
 function update(input,change=false){
  const box=input.closest('[data-az-date]')
  const hidden=box.querySelector('input[type=hidden]')
  const value=parse(input.value,box.dataset.azDate==='month')
  input.setCustomValidity(input.value.trim()&&!value?'Tarix formatını yoxlayın.':'')
  hidden.value=value
  if(change&&input.validity.valid){
   input.value=display(value)
   hidden.dispatchEvent(new Event('change',{bubbles:true}))
  }
 }
 function open(button){
  const box=button.closest('[data-az-date]')
  const input=box.querySelector('input:not([type=hidden])')
  const monthOnly=box.dataset.azDate==='month'
  const selected=box.querySelector('input[type=hidden]').value
  let [year,month]=(selected||today()).split('-').map(Number)
  const dialog=document.createElement('dialog')
  dialog.className='az-calendar'
  dialog.setAttribute('aria-label',monthOnly?'Ay seçin':'Tarix seçin')
  dialog.onclose=()=>{dialog.remove();if(button.isConnected)button.focus()}
  function choose(value){
   dialog.close()
   input.value=display(value)
   update(input,true)
  }
  function paint(){
   const title=months[month-1]+' '+year
   dialog.innerHTML='<button type="button" class="dismiss" aria-label="Bağla" data-calendar="close">×</button>'+
    '<h2>'+title+'</h2><div class="actions"><button type="button" aria-label="Əvvəlki ay" data-calendar="prev">‹</button>'+
    '<label>İl<input type="number" min="1" max="9999" value="'+year+'"></label>'+
    '<label>Ay<select>'+months.map((name,i)=>'<option value="'+(i+1)+'" '+(month===i+1?'selected':'')+'>'+name+'</option>').join('')+
    '</select></label><button type="button" aria-label="Növbəti ay" data-calendar="next">›</button></div>'
   if(monthOnly){dialog.innerHTML+='<button type="button" data-calendar="choose">Ayı seç</button>';return}
   const offset=(utc(year,month,1).getUTCDay()+6)%7
   const count=utc(year,month+1,0).getUTCDate()
   dialog.innerHTML+='<div class="calendar-days">'+weekdays.map(day=>'<span>'+day+'</span>').join('')+
    '<span></span>'.repeat(offset)+Array.from({length:count},(_,i)=>{
      const day=i+1,value=iso(year,month,day)
      return '<button type="button" aria-pressed="'+(selected===value)+'" aria-label="'+day+' '+title+'" data-day="'+day+'">'+day+'</button>'
    }).join('')+'</div>'
  }
  dialog.onchange=e=>{
   const value=Number(e.target.value)
   if(e.target.matches('select')&&value>=1&&value<=12)month=value
   if(e.target.matches('input')&&Number.isInteger(value)&&value>=1&&value<=9999)year=value
   paint()
  }
  dialog.onclick=e=>{
   const action=e.target.dataset.calendar
   if(action==='close'){dialog.close();return}
   if(action==='choose'){choose(iso(year,month));return}
   if(e.target.dataset.day){choose(iso(year,month,Number(e.target.dataset.day)));return}
   if(action==='prev'||action==='next'){
    const date=utc(year,month+(action==='next'?1:-1),1)
    if(date.getUTCFullYear()<1||date.getUTCFullYear()>9999)return
    year=date.getUTCFullYear();month=date.getUTCMonth()+1
    paint();dialog.querySelector('[data-calendar='+action+']').focus()
   }
  }
  paint();document.body.append(dialog);dialog.showModal()
 }
 document.addEventListener('input',e=>{if(e.target.matches('[data-az-date] input[type=text]'))update(e.target)})
 document.addEventListener('change',e=>{if(e.target.matches('[data-az-date] input[type=text]'))update(e.target,true)})
 document.addEventListener('click',e=>{const button=e.target.closest('[data-open-calendar]');if(button)open(button)})
 return {display,timestamp,timestampSeconds,epoch,today,parse,months,weekdays}
})()
