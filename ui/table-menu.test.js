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
// A single detailed value in the last data column is still real data.
const longValue='Synthetic long address information exceeding forty-three characters';
const last=cell('');last.cellIndex=1;last.closest=()=>({tHead:{rows:[{cells:[cell('Kod'),cell('Address')]}]}});last.querySelector=()=>({dataset:{v:JSON.stringify(['kind','id',[['Address',longValue]]])}});
assert.equal(menu.textOf(last),longValue);
const overflow=cell('');overflow.cellIndex=1;overflow.closest=()=>({tHead:{rows:[{cells:[cell('Kod'),cell('\u018ftrafl\u0131')]}]}});overflow.querySelector=last.querySelector;
assert.equal(menu.textOf(overflow),'');
assert.equal(menu.searchValue({...cell('123,45 AZN'),dataset:{search:'12345'}}),'12345');
assert.equal(menu.searchValue({...cell('02.01.2027'),dataset:{search:'2027-01-02'}}),'2027-01-02');
assert.equal(menu.searchValue(cell('Ordinary text')),'Ordinary text');
console.log('Long final values and raw amount/date search tests passed');
