const assert=require('node:assert/strict')
const menu=require('./table-menu.js')
assert(menu.compare('2','10')<0)
assert(menu.compare('10','2')>0)
assert.equal(menu.compare('Bakı','Bakı'),0)
const cell=(text,hidden=false)=>({hidden,textContent:text,cloneNode(){return{textContent:text,querySelectorAll(){return []}}},querySelector(){return null}})
const table={tHead:{rows:[{cells:[cell('Kod'),cell('Ad'),cell('Ətraflı'),cell('Gizli',true)]}]}}
const row={cells:[cell('123'),cell('Test'),cell('Bax'),cell('Saklı',true)]}
assert.deepEqual(menu.rowValues(table,row),[{header:'Kod',value:'123',visible:true},{header:'Ad',value:'Test',visible:true}])
console.log('Shared table menu data, visible columns and natural sort tests passed')