Set-Location $PSScriptRoot
$ErrorActionPreference = 'Stop'; $env:CARGO_HOME = "$pwd\cargo"; $env:RUSTUP_HOME = "$pwd\rust"; $env:Path = "$pwd\cargo\bin;$pwd\llvm\bin;$env:Path"; $env:CC = 'clang'; $env:AR = 'llvm-ar'; $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = 'clang'; $env:CARGO_BUILD_JOBS = '7'; $env:RUSTFLAGS = "-L native=$pwd\gcc"; 
cargo test --locked --offline --release
if ($LASTEXITCODE) { throw 'Tests' }
cargo build --locked --offline --release
if ($LASTEXITCODE) { throw 'Build' }
.\package.ps1
