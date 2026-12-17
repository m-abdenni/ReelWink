# Dot-source this file to use the optional local GNU Rust + LLVM MinGW tools.
$env:RUSTUP_HOME = "$PSScriptRoot\.tools\rustup"
$env:CARGO_HOME = "$PSScriptRoot\.tools\cargo"
$llvm = "$PSScriptRoot\.tools\mingw64"
$lib = "$llvm\x86_64-w64-mingw32\lib"
$env:Path = "$env:CARGO_HOME\bin;$llvm\bin;$env:Path"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = 'clang.exe'
if (!(Test-Path "$lib\libgcc_eh.a")) {
 Copy-Item "$lib\libunwind.a" "$lib\libgcc_eh.a"
}
if (!(Test-Path "$lib\libgcc.a")) {
 Copy-Item "$llvm\lib\clang\20\lib\windows\libclang_rt.builtins-x86_64.a" "$lib\libgcc.a"
}

