@echo off
rem Puts the newest published smooth.exe in place of the one in this folder. Runs only when somebody starts it,
rem here or with a button in the settings of Smooth.
rem Uses nothing but what Windows brings, needs no administrator, and never argues with the virus scanner.
rem A copy in another folder, such as the downloaded one, works on the Smooth that is installed, if there is one.
rem With the newest version come its scripts, this one included, each compared with its published SHA-256.
rem   /version X.Y.Z  puts that published version in place instead, newer or older, with the settings it had
rem   /newest         says that this version is also the newest one
rem   /q              does not wait for a key at the end
rem   /from <folder>  takes the files from a folder instead of the network; for the automatic checks
setlocal DisableDelayedExpansion
set "SYS=%SystemRoot%\System32"
set "PAGE=https://github.com/Pedrohcbx/smooth-mex/releases"
set "FROM="
set "PICK="
set "NEWEST="
set "PROTO==https"
set "QUIET="
set "COMP="
set "SELF="
:args
if "%~1"=="" goto ready
if /I "%~1"=="/q" set "QUIET=1"
if /I "%~1"=="/newest" set "NEWEST=1"
if /I "%~1"=="/from" (
  set "FROM=file:///%~f2"
  set "PROTO==file"
  shift /1
)
if /I "%~1"=="/version" (
  set "PICK=%~2"
  shift /1
)
rem From 1 on: a plain shift would move the path of this file, %%0, as well.
shift /1
goto args
:ready
rem Digits and dots, and nothing else: it becomes part of an address and of a file name.
if defined PICK for /f "eol=0 delims=0123456789." %%c in ("%PICK%") do goto badpick
if not defined PICK set "NEWEST=1"
if defined PICK (set "NET=%PAGE%/download/v%PICK%") else set "NET=%PAGE%/latest/download"
if not defined FROM set "FROM=%NET%"
if not "%FROM%"=="%NET%" if defined PICK set "FROM=%FROM%/v%PICK%"
set "FROM=%FROM:\=/%"
if defined SMOOTH_HOME (set "DATA=%SMOOTH_HOME%") else set "DATA=%LOCALAPPDATA%\Smooth"

echo.
echo  Atualizar o Smooth
echo  ------------------
cd /d "%~dp0" || goto folder
set "HOME=%LOCALAPPDATA%\Programs\Smooth"
if /I "%CD%"=="%HOME%" goto here
if not exist "%HOME%\smooth.exe" goto here
echo  O Smooth instalado fica em outra pasta. Vou atualizar o de la.
cd /d "%HOME%" || goto folder
:here
echo  Pasta: %CD%
echo.
if not exist smooth.exe goto missing
if not exist voltar-versao.cmd goto noway

if defined PICK (echo  Procurando a versao %PICK%...) else echo  Procurando a ultima versao...
call :fetch SHA256SUMS.txt SHA256SUMS.new.txt || goto offline
call :published smooth.exe
if not defined WANT goto wrong
set "NEW=%WANT%"
call :hash smooth.exe
if /I "%HASH%"=="%NEW%" goto current

echo  Baixando. O Smooth continua aberto.
call :fetch smooth.exe smooth.new.exe || goto offline
rem The mark a browser leaves, so that Windows looks at this file as at any other download.
2>nul >"smooth.new.exe:Zone.Identifier" (
  echo [ZoneTransfer]
  echo ZoneId=3
)
call :hash smooth.new.exe
if not defined HASH goto blocked
if /I not "%HASH%"=="%NEW%" goto wrong
echo  SHA-256 conferido: %NEW%
call :companion

echo  Fechando o Smooth. A barra do Windows volta por alguns segundos.
call :stop || goto busy

rem The program from before stays until the next update, together with the settings it understands.
copy /y smooth.exe smooth.anterior.exe >nul || goto unchanged
if exist "%DATA%\config.anterior.toml" del /q "%DATA%\config.anterior.toml"
if exist "%DATA%\config.toml" (
  copy /y "%DATA%\config.toml" "%DATA%\config.anterior.toml" >nul || goto unchanged
)
rem And once more under its number, for the day somebody chooses that version again.
call :number
if defined NUMBER if exist "%DATA%\config.toml" copy /y "%DATA%\config.toml" "%DATA%\config.%NUMBER%.toml" >nul
if not exist smooth.new.exe goto blockedclosed
rem One step: there is no moment without a smooth.exe.
move /y smooth.new.exe smooth.exe >nul || goto unchanged
call :hash smooth.exe
if /I not "%HASH%"=="%NEW%" goto blockedlate
rem The one from before stays, too. Without a new one there is nothing to go back to.
if exist companion.anterior rmdir /s /q companion.anterior
if defined COMP call :swap

if not defined PICK goto open
if exist "%DATA%\config.%PICK%.toml" (
  copy /y "%DATA%\config.%PICK%.toml" "%DATA%\config.toml" >nul && echo  As configuracoes que a %PICK% tinha voltaram.
) else echo  Nao ha configuracoes guardadas da %PICK%. Ela fica com as atuais.
:open
echo  Abrindo a outra versao...
start "" smooth.exe
echo.
echo  Se o Defender acusar o arquivo, responda N e nao crie excecao.
set "TRIES=0"
:ask
set "ANSWER="
set /p "ANSWER= O Smooth abriu direito? [S/N] "
if /I "%ANSWER%"=="S" goto good
if /I "%ANSWER%"=="N" goto back
set /a TRIES+=1
if %TRIES% LSS 5 goto ask
:good
echo.
echo  Pronto. Para voltar a versao anterior, abra o voltar-versao.cmd.
if defined NEWEST for %%f in (voltar-versao.cmd restaurar-barra.cmd atualizar-smooth.cmd) do call :renew %%f
set "CODE=0"
goto end

:back
echo.
call "%CD%\voltar-versao.cmd" /q
if errorlevel 1 (set "CODE=1") else set "CODE=2"
goto end

:current
if defined PICK (echo  Voce ja esta na versao %PICK%.) else echo  Voce ja tem a ultima versao.
if not exist companion\src\main.ts call :companion
if defined COMP call :swap
if defined NEWEST for %%f in (voltar-versao.cmd restaurar-barra.cmd atualizar-smooth.cmd) do call :renew %%f
set "CODE=0"
goto end
:badpick
echo  O numero da versao deve ser como 0.5.0. Nada mudou.
goto failed
:folder
echo  Nao consegui abrir a pasta deste arquivo.
goto failed
:missing
echo  O smooth.exe nao esta nesta pasta. Se ele sumiu, veja o Historico de protecao
echo  do Windows. O voltar-versao.cmd traz a versao anterior, se houver uma.
goto failed
:noway
echo  Falta o voltar-versao.cmd nesta pasta. Sem ele nao da para desfazer, entao nada foi feito.
goto failed
:offline
echo  Nao consegui baixar. Pode ser a internet, a pasta sem permissao de escrita,
echo  ou ainda nao ha versao publicada: %PAGE%
echo  Nada mudou.
goto failed
:wrong
echo  O que chegou nao e o que foi publicado: o SHA-256 nao confere. Nada mudou.
goto failed
:blocked
echo  O arquivo baixado foi apagado ou bloqueado, provavelmente pelo Defender.
echo  Pare aqui e nao crie excecao. A sua versao atual nao mudou.
goto failed
:blockedclosed
echo  O arquivo baixado sumiu, provavelmente por causa do Defender.
echo  Pare aqui e nao crie excecao. A sua versao atual vai abrir de novo.
start "" smooth.exe
goto failed
:blockedlate
echo  A versao nova foi bloqueada depois da troca, provavelmente pelo Defender.
echo  Nao crie excecao. Voltando para a versao anterior.
goto back
:busy
echo  O Smooth nao fechou. Feche-o e tente de novo. Nada mudou.
goto failed
:unchanged
echo  Nao consegui trocar o arquivo. A sua versao atual vai abrir de novo.
start "" smooth.exe
:failed
set "CODE=1"
:end
if exist smooth.new.exe del /q smooth.new.exe
if exist SHA256SUMS.new.txt del /q SHA256SUMS.new.txt
if exist companion.new.zip del /q companion.new.zip
if exist companion.new rmdir /s /q companion.new
echo.
rem One block, read as a whole before it runs: after the move there is another text in this file.
if defined SELF (
  move /y atualizar-smooth.cmd.new atualizar-smooth.cmd >nul
  if not defined QUIET pause
  exit /b %CODE%
)
if not defined QUIET pause
exit /b %CODE%

rem :fetch <published name> <file>. Only https, also after a redirect. -q: no settings from elsewhere.
:fetch
if exist "%~2" del /q "%~2"
"%SYS%\curl.exe" -q --fail --location --silent --show-error --proto "%PROTO%" --proto-redir "%PROTO%" --connect-timeout 15 --max-time 600 --max-filesize 50000000 --output "%~2" "%FROM%/%~1"
exit /b %errorlevel%

rem :published <name>: its sum from the list, in WANT. Only lines that look like one count.
:published
set "WANT="
for /f "tokens=1,2" %%a in ('%SYS%\findstr.exe /r /x /c:"[0-9a-f][0-9a-f]*  [a-zA-Z0-9.-]*" SHA256SUMS.new.txt') do if /I "%%b"=="%~1" set "WANT=%%a"
exit /b 0

rem :hash <file>: its SHA-256 in HASH, or nothing if it cannot be read.
:hash
set "HASH="
if not exist "%~1" exit /b 0
for /f %%h in ('%SYS%\certutil.exe -hashfile "%~1" SHA256 ^| %SYS%\findstr.exe /r /x /c:"[0-9a-fA-F][0-9a-fA-F]*"') do set "HASH=%%h"
exit /b 0

rem :number: the version of the program here, in NUMBER. 0.5.0 is the only published one that cannot say it to a script.
:number
set "NUMBER="
for /f "tokens=2" %%v in ('.\smooth.exe --version 2^>nul') do set "NUMBER=%%v"
if defined NUMBER for /f "eol=0 delims=0123456789." %%c in ("%NUMBER%") do set "NUMBER="
if not defined NUMBER set "NUMBER=0.5.0"
exit /b 0

rem :renew <script>: the published one in place of the one here. This file itself has to wait for the very end.
:renew
call :published %1
if not defined WANT exit /b 0
call :hash %1
if /I "%HASH%"=="%WANT%" exit /b 0
call :fetch %1 %1.new || goto notrenewed
2>nul >"%~1.new:Zone.Identifier" (
  echo [ZoneTransfer]
  echo ZoneId=3
)
call :hash %1.new
if not defined HASH goto notrenewed
if /I not "%HASH%"=="%WANT%" goto notrenewed
if /I "%~1"=="atualizar-smooth.cmd" (set "SELF=1") else move /y %1.new %1 >nul || goto notrenewed
echo  %~1 renovado, SHA-256 conferido.
exit /b 0
:notrenewed
if exist %1.new del /q %1.new
echo  O %~1 ficou como estava: o novo nao chegou, foi bloqueado ou nao confere.
exit /b 0

rem :companion: the text files for Node.js, unpacked and ready in companion.new. Smooth works without them, so nothing here stops an update.
:companion
set "COMP="
call :published companion.zip
if not defined WANT exit /b 0
if exist companion.new rmdir /s /q companion.new
call :fetch companion.zip companion.new.zip || goto nocompanion
call :hash companion.new.zip
if not defined HASH goto nocompanion
if /I not "%HASH%"=="%WANT%" goto nocompanion
mkdir companion.new || goto nocompanion
"%SYS%\tar.exe" -xf companion.new.zip -C companion.new || goto nocompanion
if not exist companion.new\companion\src\main.ts goto nocompanion
set "COMP=1"
echo  Companheiro baixado, SHA-256 conferido.
exit /b 0
:nocompanion
echo  O companheiro ficou como estava: o novo nao chegou, foi bloqueado ou nao confere.
exit /b 0

:swap
if exist companion move companion companion.anterior >nul || exit /b 0
move companion.new\companion companion >nul
exit /b 0

rem Ask Smooth to leave, and wait for its guard too: by then the Windows taskbar is back.
:stop
smooth.exe --quit
for /l %%i in (1,1,30) do (
  "%SYS%\tasklist.exe" /FI "USERNAME eq %USERNAME%" /FI "IMAGENAME eq smooth.exe" 2>nul | "%SYS%\find.exe" /I "smooth.exe" >nul || exit /b 0
  "%SYS%\ping.exe" -n 2 127.0.0.1 >nul
)
exit /b 1
