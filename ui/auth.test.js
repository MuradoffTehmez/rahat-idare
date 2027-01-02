const assert=require('node:assert/strict'),fs=require('node:fs'),auth=require('./auth.js')
const initial=auth.render(true),login=auth.render(false,'login'),register=auth.render(false,'register'),activate=auth.render(false,'activate'),help=auth.render(false,'help')
assert(initial.includes('data-op="init"')&&!initial.includes('data-v="register"'))
assert(login.includes('data-op="login"')&&login.includes('name="rememberName"')&&login.includes('authHelp'))
assert(register.includes('data-op="registrationRequest"')&&register.includes('name="father"')&&register.includes('name="pw"')&&register.includes('name="confirmPw"'))
assert(!register.includes('name="role"')&&!register.includes('name="rights"'))
assert(activate.includes('data-op="registerInvite"')&&(activate.match(/data-otp=/g)||[]).length===8&&!activate.includes('name="name"')&&!activate.includes('name="pw"'))
assert(help.includes('data-op="recoveryRequest"'))
assert(auth.render(false,'login',false,true).includes('data-a="authReturn"'))
assert(!login.includes('data-a="authReturn"'))
const mock={querySelectorAll:()=>Array.from('01234567',value=>({value}))};assert.equal(auth.code(mock),'01234567')
const app=fs.readFileSync(__dirname+'/app.js','utf8').replace(/\r\n/g,'\n'),css=fs.readFileSync(__dirname+'/style.css','utf8')
assert(app.includes('authUi.bindCode(form)')&&app.includes('authUi.code(el)')&&app.includes("call('recoveryList')"))
assert(app.includes("role==='admin'")&&app.includes("call('inviteRevoke'"))
assert(app.includes("localStorage.setItem('rahat.rememberName',name)")&&app.includes("localStorage.removeItem('rahat.rememberName')"))
assert(css.includes('background:#102b3f')&&css.includes('margin:auto!important')&&css.includes('input.filled')&&css.includes('::-ms-reveal'))
console.log('Corporate authentication, separate registration/activation/recovery, eight-digit input and username storage checks passed')

assert(app.includes("document.onchange=e=>{if(!role||main.dataset.page==='auth'||e.target.closest('.corporate-auth'))return;"))
assert(app.includes('function render(){\n if(!role)return;'))

/* Exercise the actual global change listener: editing/blur must not repaint auth. */
const vm=require('node:vm'),start=app.indexOf('document.onchange=e=>'),end=app.indexOf('function updateSearch(',start)
let renders=0
const ctx={document:{},role:'',main:{dataset:{page:'auth'}},filter:'',page:1,render:()=>renders++}
vm.runInNewContext(app.slice(start,end),ctx)
const target={id:'auth-name',value:'synthetic',closest:()=>true}
ctx.document.onchange({target});assert.equal(renders,0)
ctx.role='admin';ctx.document.onchange({target});assert.equal(renders,0)
ctx.main.dataset.page='u';ctx.document.onchange({target:{id:'filter',value:'A',closest:()=>false}});assert.equal(renders,1);assert.equal(ctx.filter,'A')
console.log('Actual change listener retains auth position and normal table filtering')
assert(login.includes('auth-secret-control')&&css.includes('.auth-secret-control:focus-within')&&css.includes('.auth-secret-control input'))

assert(help.includes('name="name"')&&!help.includes('name="pw"')&&!help.includes('name="first"'))
assert(app.includes('Təsdiq gözləyir · ')&&app.includes('Son giriş: '))

assert(app.includes('card.append(details,actions)')&&app.includes('details.append(heading,desc,date)')&&css.includes('.invite-list article.recovery-card')&&css.includes('.recovery-actions button'))

for(const action of ['approve','reject','revoke'])assert(app.includes('controls.append('+action+')'))

const canLine=app.match(/^const can=k=>.*$/m)[0];const legacy={role:'operator',grants:['audit','audit.export','units']};assert.equal(vm.runInNewContext(canLine+';can("audit")',{...legacy}),false);assert.equal(vm.runInNewContext(canLine+';can("audit.export")',{...legacy}),false);assert.equal(vm.runInNewContext(canLine+';can("units")',{...legacy}),true);assert.equal(vm.runInNewContext(canLine+';can("audit")',{role:'admin',grants:[]}),true);
