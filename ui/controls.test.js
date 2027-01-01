const assert=require('node:assert/strict')
const vm=require('node:vm')
const fs=require('node:fs')
const listeners={}
let selected=null, prevented=false
const make=(tag)=>({tag,isConnected:true,matches(s){return s.split(',').includes(tag)},closest(s){return s.split(',').includes(tag)?this:null}})
const doc={activeElement:make('body'),addEventListener(n,f){(listeners[n]??=[]).push(f)},createRange(){return {selectNodeContents(el){this.target=el}}}}
const sel={anchorNode:null,removeAllRanges(){selected=null},addRange(r){selected=r.target}}
vm.runInNewContext(fs.readFileSync(__dirname+'/controls.js','utf8'),{document:doc,window:{getSelection:()=>sel}})
const hit=(el)=>listeners.pointerdown[0]({target:el})
const ctrl=(key='a')=>{prevented=false;for(const f of listeners.keydown)f({target:doc.activeElement,key,ctrlKey:true,preventDefault(){prevented=true}})}
const value=make('dd')
hit(value);ctrl();assert(prevented);assert.equal(selected,value)
const cell=make('td')
hit(cell);ctrl();assert.equal(selected,cell)
const input=make('input')
doc.activeElement=input;hit(input);selected=null;ctrl();assert(!prevented);assert.equal(selected,null)
doc.activeElement=make('textarea');ctrl();assert(!prevented)
doc.activeElement=make('body');hit(doc.activeElement);selected=null;ctrl();assert(prevented);assert.equal(selected,null)
hit(value);value.isConnected=false;ctrl();assert.equal(selected,null)
ctrl('c');assert(!prevented)
console.log('Scoped Ctrl+A tests passed')
const context=(target)=>{
 let blocked=false
 listeners.contextmenu[0]({target,preventDefault(){blocked=true}})
 return blocked
}
assert(context(make('body')))
assert(context(make('dd')))
assert(context(make('td')))
assert(!context(make('textarea')))
assert(!context({closest:s=>s.includes('input:not')?{}:null}))
assert(!context({closest:()=>null,isContentEditable:true}))
console.log('Scoped right-click menu tests passed')