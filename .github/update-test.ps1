# Tries atualizar-smooth.cmd and voltar-versao.cmd with a stand-in for smooth.exe and files from a folder.
# The stand-in runs until it is told to quit, and writes down which version it is.
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:RUNNER_TEMP 'update'
$repo = (Get-Location).Path
New-Item -ItemType Directory $root, "$root\build" -Force | Out-Null
@'
use std::{env, fs, path::PathBuf, thread, time::Duration};
fn main() {
    let home = PathBuf::from(env::var_os("SMOOTH_HOME").unwrap());
    let quit = home.join("quit");
    if env::args().nth(1).as_deref() == Some("--quit") {
        if !home.join("deaf").exists() {
            fs::write(quit, "").unwrap();
        }
        return;
    }
    if env::args().nth(1).as_deref() == Some("--version") {
        println!("Smooth {}", env!("NUMBER"));
        return;
    }
    let _ = fs::remove_file(&quit);
    fs::write(home.join("ran.txt"), env!("VERSION")).unwrap();
    while !quit.exists() {
        thread::sleep(Duration::from_millis(50));
    }
}
'@ | Set-Content -Encoding ascii "$root\build\main.rs"
foreach ($v in 'one', 'two') {
  $env:VERSION = $v
  $env:NUMBER = @{ one = '1.0.0'; two = '2.0.0' }[$v]
  rustc --edition 2021 -o "$root\build\$v.exe" "$root\build\main.rs"
  if ($LASTEXITCODE) { throw 'The stand-in does not compile' }
}
$one = (Get-FileHash "$root\build\one.exe").Hash
$two = (Get-FileHash "$root\build\two.exe").Hash

function Check($ok, $what) { if (-not $ok) { throw "Failed: $what" } }
function Text($file) { (Get-Content -Raw "$env:SMOOTH_HOME\$file").Trim() }
function Companion { (Get-Content -Raw "$here\companion\src\main.ts").Trim() }
function Sum($file) { (Get-FileHash "$here\$file").Hash }
# Starting goes through the shell, so it takes a moment.
function Runs($version) {
  foreach ($i in 1..40) {
    if ((Test-Path "$env:SMOOTH_HOME\ran.txt") -and (Text 'ran.txt') -eq $version -and (Get-Process smooth -ErrorAction SilentlyContinue)) { return $true }
    Start-Sleep -Milliseconds 250
  }
  $false
}
# A new folder with version one in it, and version two published. The space is on purpose.
function Fresh($name) {
  Write-Host "--- $name"
  Get-Process smooth -ErrorAction SilentlyContinue | Stop-Process -Force
  $script:here = "$root\$name\my programs"
  # Not here, though: it becomes an address.
  $script:from = "$root\$name\from"
  $env:SMOOTH_HOME = "$root\$name\home"
  New-Item -ItemType Directory $here, $from, $env:SMOOTH_HOME | Out-Null
  Copy-Item "$repo\*.cmd" $here
  Copy-Item "$repo\*.cmd" $from
  Copy-Item "$root\build\one.exe" "$here\smooth.exe"
  Copy-Item "$root\build\two.exe" "$from\smooth.exe"
  Set-Content "$env:SMOOTH_HOME\config.toml" 'settings of one'
  New-Item -ItemType Directory "$here\companion\src", "$root\$name\companion\src" | Out-Null
  Set-Content "$here\companion\src\main.ts" 'one'
  Set-Content "$root\$name\companion\src\main.ts" 'two'
  Compress-Archive "$root\$name\companion" "$from\companion.zip"
  Publish
  Start-Process "$here\smooth.exe"
  Check (Runs 'one') 'version one runs'
}
function Publish {
  param($at = $from)
  Get-ChildItem "$at\*" -File -Exclude SHA256SUMS.txt | ForEach-Object { "$((Get-FileHash $_).Hash.ToLower())  $($_.Name)" } | Set-Content -Encoding ascii "$at\SHA256SUMS.txt"
}
# Runs a script with its answer, and gives back the exit code. One that waits for ever is a failure.
# The program it starts inherits the files, and keeps them open, so every run has its own.
$script:runs = 0
function Script($name, $arguments, $answer = '') {
  $script:runs++
  $io = "$root\run$($script:runs)"
  Set-Content -Encoding ascii "$io-answer.txt" $answer
  $p = Start-Process "$env:SystemRoot\System32\cmd.exe" "/d /c `"`"$here\$name`" $arguments`"" -PassThru -NoNewWindow -RedirectStandardInput "$io-answer.txt" -RedirectStandardOutput "$io-out.txt" -RedirectStandardError "$io-err.txt"
  $null = $p.Handle
  $ended = $p.WaitForExit(120000)
  $script:said = Get-Content "$io-out.txt", "$io-err.txt" | Out-String
  Write-Host $said
  if (-not $ended) { throw "$name did not end" }
  $p.ExitCode
}
function Update($answer = '', $more = '') { Script 'atualizar-smooth.cmd' "/q /from `"$from`" $more" $answer }
function Untouched {
  Check ((Sum 'smooth.exe') -eq $one) 'the program is the one from before'
  Check ((Text 'config.toml') -eq 'settings of one') 'the settings are the ones from before'
  Check (-not (Test-Path "$here\smooth.new.exe")) 'nothing is left over'
  Check ((Companion) -eq 'one') 'the companion is the one from before'
  Check ((Test-Path "$here\companion.new", "$here\companion.new.zip", "$here\companion.anterior") -notcontains $true) 'nothing of the companion is left over'
  Check (-not (Test-Path "$here\SHA256SUMS.new.txt")) 'no list is left over'
}

try {
  Fresh 'update'
  foreach ($f in 'atualizar-smooth.cmd', 'voltar-versao.cmd', 'restaurar-barra.cmd') { Add-Content -Encoding ascii "$from\$f" 'rem newer' }
  Publish
  # Its sum is from before this change, so it must not be taken.
  Add-Content -Encoding ascii "$from\restaurar-barra.cmd" 'rem and changed'
  Check ((Update 'S') -eq 0) 'it ends well'
  Check ((Sum 'smooth.exe') -eq $two) 'version two is in place'
  Check ((Sum 'smooth.anterior.exe') -eq $one) 'version one is kept'
  Check ((Companion) -eq 'two') 'the companion is the new one'
  Check ((Get-Content -Raw "$here\companion.anterior\src\main.ts").Trim() -eq 'one') 'its companion is kept'
  Check ((Text 'config.anterior.toml') -eq 'settings of one') 'its settings are kept'
  Check ((Get-Content -Raw "$here\smooth.exe:Zone.Identifier") -match 'ZoneId=3') 'Windows is told where it came from'
  foreach ($f in 'atualizar-smooth.cmd', 'voltar-versao.cmd') {
    Check ((Sum $f) -eq (Get-FileHash "$from\$f").Hash) "$f is the new one"
    Check ((Get-Content -Raw "$here\${f}:Zone.Identifier") -match 'ZoneId=3') 'Windows is told where it came from'
  }
  Check ((Sum 'restaurar-barra.cmd') -eq (Get-FileHash "$repo\restaurar-barra.cmd").Hash) 'a script with a wrong sum is not taken'
  Check ($said -match 'restaurar-barra.cmd ficou como estava') 'it says so'
  Check (-not (Get-ChildItem $here -Filter *.new)) 'no script is left over'
  Check (Runs 'two') 'version two runs'
  Check ((Update) -eq 0) 'a second time there is nothing to do'
  Check ((Sum 'smooth.anterior.exe') -eq $one) 'version one is still kept'
  Set-Content "$env:SMOOTH_HOME\config.toml" 'settings of two'
  Check ((Script 'voltar-versao.cmd' '/q') -eq 0) 'going back ends well'
  Untouched
  Check (Runs 'one') 'version one runs again'
  Check ((Script 'voltar-versao.cmd' '/q') -eq 1) 'there is nothing older'
  Untouched

  Fresh 'choose'
  foreach ($v in 'one', 'two') {
    $at = "$from\v" + @{ one = '1.0.0'; two = '2.0.0' }[$v]
    New-Item -ItemType Directory $at | Out-Null
    Copy-Item "$root\build\$v.exe" "$at\smooth.exe"
    Publish $at
  }
  Check ((Update 'S' '/version 2.0.0') -eq 0) 'choosing the newer one ends well'
  Check ((Sum 'smooth.exe') -eq $two) 'version two is in place'
  Check (Runs 'two') 'version two runs'
  Check ($said -match 'Nao ha configuracoes guardadas') 'it says that the settings stay'
  Check ((Text 'config.toml') -eq 'settings of one') 'the settings stay'
  Check ((Text 'config.1.0.0.toml') -eq 'settings of one') 'they are kept under the version'
  Set-Content "$env:SMOOTH_HOME\config.toml" 'settings of two'
  Check ((Update 'S' '/version 1.0.0') -eq 0) 'choosing the older one ends well'
  Untouched
  Check (Runs 'one') 'version one runs again'
  Check ((Text 'config.2.0.0.toml') -eq 'settings of two') 'the settings of version two wait for it'
  Check ((Update '' '/version 1.0.0') -eq 0) 'choosing the present one ends well'
  Check ($said -match 'ja esta na versao 1.0.0') 'it says that there is nothing to do'
  Check ((Update 'N' '/version 2.0.0') -eq 2) 'it can be refused'
  Untouched
  Check (Runs 'one') 'version one runs again'
  Check ((Update '' '/version 3.0.0') -eq 1) 'a version that does not exist stops it'
  Check ($said -match 'Nao consegui baixar') 'it says why'
  Untouched
  Check ((Update '' '/version 1.0.0..\x') -eq 1) 'anything but a number stops it'
  Check ($said -match 'O numero da versao') 'it says why'
  Untouched

  Fresh 'companion-with-a-wrong-sum'
  Add-Content "$from\companion.zip" 'x'
  Check ((Update 'S') -eq 0) 'the program is updated all the same'
  Check ((Sum 'smooth.exe') -eq $two) 'version two is in place'
  Check ((Companion) -eq 'one') 'the companion is not taken'
  Check ($said -match 'O companheiro ficou como estava') 'it says so'
  Copy-Item "$root\update\from\companion.zip" $from
  Publish
  Remove-Item "$here\companion" -Recurse
  Check ((Update) -eq 0) 'with the newest version, too'
  Check ((Companion) -eq 'two') 'one that is missing is fetched'

  Fresh 'refused'
  Check ((Update 'N') -eq 2) 'it says that it went back'
  Untouched
  Check (Runs 'one') 'version one runs again'

  Fresh 'another-copy'
  # As if version one were installed, and the script beside the downloaded files were started.
  $local = $env:LOCALAPPDATA
  $env:LOCALAPPDATA = "$root\another-copy\local"
  $installed = "$env:LOCALAPPDATA\Programs\Smooth"
  New-Item -ItemType Directory $installed | Out-Null
  Copy-Item "$here\*" $installed
  # The script of an older version, which knows nothing of this.
  Set-Content -Encoding ascii "$installed\atualizar-smooth.cmd" '@exit /b 9'
  try { Check ((Update 'S') -eq 0) 'it ends well' } finally { $env:LOCALAPPDATA = $local }
  Check ((Get-FileHash "$installed\smooth.exe").Hash -eq $two) 'the installed program is the new one'
  Check ((Get-FileHash "$installed\atualizar-smooth.cmd").Hash -eq (Get-FileHash "$from\atualizar-smooth.cmd").Hash) 'its script too'
  Check ((Sum 'smooth.exe') -eq $one) 'the other copy is left alone'
  Check (Runs 'two') 'version two runs'

  Fresh 'wrong-sum'
  Add-Content "$from\smooth.exe" 'x'
  Check ((Update) -eq 1) 'it stops'
  Check ($said -match 'nao e o que foi publicado') 'it says why'
  Untouched
  Check (Runs 'one') 'version one was left alone'

  Fresh 'not-all-there'
  Remove-Item "$from\smooth.exe"
  Check ((Update) -eq 1) 'it stops'
  Check ($said -match 'Nao consegui baixar') 'it says why'
  Check ($said -match 'Baixando') 'it got as far as the program'
  Untouched
  Check (Runs 'one') 'version one was left alone'

  Fresh 'nothing-published'
  Remove-Item "$from\*"
  Check ((Update) -eq 1) 'it stops'
  Check ($said -match 'Nao consegui baixar') 'it says why'
  Untouched

  Fresh 'does-not-close'
  Set-Content "$env:SMOOTH_HOME\deaf" ''
  Check ((Update) -eq 1) 'it stops'
  Check ($said -match 'O Smooth nao fechou') 'it says why'
  Untouched
  Check (Runs 'one') 'version one was left alone'
} finally {
  Get-Process smooth -ErrorAction SilentlyContinue | Stop-Process -Force
}
Write-Host 'All of it works.'
