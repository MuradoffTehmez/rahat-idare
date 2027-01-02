const assert=require('node:assert/strict')
const about=require('./about.js')
class Node{constructor(tag,doc){this.tag=tag;this.ownerDocument=doc;this.children=[];this.dataset={};this.textContent='';this.className=''}append(...items){this.children.push(...items)}replaceChildren(...items){this.children=items}setAttribute(key,value){this[key]=value}set innerHTML(_){throw Error('Unsafe HTML sink')}}
const doc={createElement:tag=>new Node(tag,doc)}
const container=new Node('section',doc)
const tree=()=>{const visit=n=>[n,...n.children.flatMap(visit)];return visit(container)}
const text=()=>tree().map(n=>n.textContent)
assert.equal(about.date('20270102'),'02.01.2027');assert.equal(about.date(null),'-');assert.equal(about.size(1048576),(1).toLocaleString('az-AZ',{minimumFractionDigits:2,maximumFractionDigits:2})+' MB')
about.mount(container,{name:'<script>',version:'1.3.0',installed:true,install_date:'20270102',size_bytes:1048576})
assert(text().some(x=>x==='<script>'));assert(!tree().some(n=>n.tag==='script'));assert(text().some(x=>x==='02.01.2027'));assert(tree().some(n=>n.dataset.v==='releases'));assert.equal(tree().filter(n=>n.tag==='article'&&!n.className).length,4)
about.mount(container,null,'Error');assert(tree().some(n=>n.dataset.a==='aboutReload'))
about.mount(container,{installed:false,database:'PostgreSQL',session_user:'Sınaq',session_login:'02.01.2027'});for(const value of ['Yerli inkişaf yığımı','PostgreSQL','Birbaşa EXE','02.01.2027','Sınaq'])assert(text().some(x=>x===value))
const official='https://cahaninsaat.az/'
about.mount(container,{name:'Rahat',primary_phone:'*8575',secondary_phone:'+994 10 398 00 00',company_website:official});assert(text().some(x=>x==='*8575'));assert(text().some(x=>x===official));assert(tree().some(n=>n.dataset.v==='company'));const resourceLinks=tree().find(n=>n.className==='about-links about-resources-links');assert.deepEqual(resourceLinks.children.map(n=>n.dataset.v),['company','issues','wiki','repository','releases','license']);assert.equal(tree().filter(n=>n.dataset.a==='productLink').length,6)
console.log('About DOM tests passed')
