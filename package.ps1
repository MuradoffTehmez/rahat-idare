$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
if((Get-AuthenticodeSignature WebView2.exe).Status -ne 'Valid'){throw 'WebView2'}
windres -i brand.rc -o brand.o -O coff
if($LASTEXITCODE){throw "brand.rc"}
rustc -C link-arg=brand.o --edition 2021 -C linker=clang -L native=gcc -O uninstall.rs -o uninstaller-stub.exe
if($LASTEXITCODE){throw 'uninstall.rs'}
rustc -C link-arg=brand.o --edition 2021 -C linker=clang -L native=gcc -O setup.rs -o stub.exe
if($LASTEXITCODE){throw 'setup.rs'}
$app=Get-Item target\release\gencler.exe
$web=Get-Item WebView2.exe
New-Item -Path "$pwd\Final" -ItemType Directory -Force|Out-Null
$out=[IO.File]::Create("$pwd\Final\Setup.exe")
try{
 foreach($part in @((Get-Item stub.exe),$app,$web)){
 $stream=$part.OpenRead()
 try{$stream.CopyTo($out)}finally{$stream.Dispose()}
 }
 $out.Write([BitConverter]::GetBytes([long]$app.Length),0,8)
 $out.Write([BitConverter]::GetBytes([long]$web.Length),0,8)
}finally{$out.Dispose()}
Get-FileHash Final\Setup.exe | Format-List
