param([switch]$PostgresPreview)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
if((Get-AuthenticodeSignature WebView2.exe).Status -ne 'Valid'){throw 'WebView2'}
windres -i brand.rc -o brand.o -O coff
if($LASTEXITCODE){throw "brand.rc"}
rustc -C link-arg=brand.o --edition 2021 -C linker=clang -L native=gcc -O uninstall.rs -o uninstaller-stub.exe
if($LASTEXITCODE){throw 'uninstall.rs'}
 # Optional local installer contact configuration is excluded from Git.
 $supportFile=Join-Path $PSScriptRoot 'installer-support.local.json'
 $oldPrimary=$env:GS_SUPPORT_PRIMARY; $oldSecondary=$env:GS_SUPPORT_SECONDARY; $oldPg=$env:GS_POSTGRES_SETUP; $env:GS_POSTGRES_SETUP=if($PostgresPreview){'1'}else{'0'}
 try{
     if(Test-Path -LiteralPath $supportFile){
         $support=Get-Content -LiteralPath $supportFile -Raw -Encoding UTF8 | ConvertFrom-Json
         foreach($n in @($support.primary,$support.secondary)){
             if($n -and $n -notmatch '^\+[0-9][0-9 ]{7,20}$'){throw 'Invalid installer support phone format'}
         }
         $env:GS_SUPPORT_PRIMARY=$support.primary
         $env:GS_SUPPORT_SECONDARY=$support.secondary
     }
     rustc -C link-arg=brand.o --edition 2021 -C linker=clang -L native=gcc -O setup.rs -o stub.exe
     if($LASTEXITCODE){throw 'setup.rs'}
 }finally{
     $env:GS_SUPPORT_PRIMARY=$oldPrimary
     $env:GS_SUPPORT_SECONDARY=$oldSecondary; $env:GS_POSTGRES_SETUP=$oldPg
 }
$app=Get-Item target\release\gencler.exe
$web=Get-Item WebView2.exe
$outputDir=if($PostgresPreview){Join-Path $pwd 'target\Postgres-Preview'}else{Join-Path $pwd 'Final'}; New-Item -Path $outputDir -ItemType Directory -Force|Out-Null
$out=[IO.File]::Create((Join-Path $outputDir 'Setup.exe'))
try{
 foreach($part in @((Get-Item stub.exe),$app,$web)){
 $stream=$part.OpenRead()
 try{$stream.CopyTo($out)}finally{$stream.Dispose()}
 }
 $out.Write([BitConverter]::GetBytes([long]$app.Length),0,8)
 $out.Write([BitConverter]::GetBytes([long]$web.Length),0,8)
}finally{$out.Dispose()}
if($PostgresPreview){
 Get-FileHash -LiteralPath (Join-Path $outputDir 'Setup.exe') | Format-List
 return
}
# Keep the user's primary installer synchronized with the validated package.
$hash=(Get-FileHash -LiteralPath 'Final\Setup.exe').Hash
Copy-Item -LiteralPath 'Final\Setup.exe' -Destination 'Setup.exe' -Force
if((Get-FileHash -LiteralPath 'Setup.exe').Hash -ne $hash){throw 'Setup hash mismatch'}
[IO.File]::WriteAllText((Join-Path $PSScriptRoot 'SHA256.txt'),"$hash  Setup.exe"+[Environment]::NewLine,[Text.UTF8Encoding]::new($false))
Get-FileHash -LiteralPath 'Setup.exe' | Format-List
