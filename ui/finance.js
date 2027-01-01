(function(root){
 const currency=new Intl.NumberFormat('az-AZ',{minimumFractionDigits:2,maximumFractionDigits:2})
 const amount=value=>currency.format(value)
 function debtRows(units,bills){
  const byUnit=new Map()
  for(const bill of bills){const id=bill[1];if(!byUnit.has(id))byUnit.set(id,[]);byUnit.get(id).push(bill)}
  return units.map(r=>{
   const l=byUnit.get(r[0])||[],o=l.filter(x=>x[8])
   return [r[0],r[1],r[4],r[11]||r[10],o.map(x=>x[5]).sort()[0],o.length,...[6,7,8].map(i=>l.reduce((a,b)=>a+b[i],0))]
  }).filter(r=>r[8])
 }
 function cardClass(label,value){
  const t=String(label).toLocaleLowerCase('az')
  if(/borc|qal[ıi]q|geri qaytar|çıxar|çıxış|məxaric|ləğv|refund|withdraw/.test(t))return 'owed'
  if(/uğursuz|uğursuzluq|failed/.test(t))return 'difference'
  if(/fərq/.test(t))return /[1-9]/.test(String(value))?'difference':'paid'
  if(/ödən|ödəniş|mədaxil|giriş|alış|alınan|yığım|tamamland/.test(t)&& !/metod/.test(t))return 'paid'
  return 'neutral'
 }
 const isFinancial=tab=>['t','b','p','d'].includes(tab)
 const isTableWorkspace=tab=>isFinancial(tab)||['z','u','rf','infra','h'].includes(tab)
 const api={amount,debtRows,cardClass,isFinancial,isTableWorkspace}
 if(typeof module==='object'&&module.exports)module.exports=api;else root.financeUi=api
})(globalThis)
