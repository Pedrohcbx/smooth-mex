@echo off
rem Puts the newest published smooth.exe in place of the one in this folder. Runs only when somebody starts it.
rem Uses nothing but what Windows brings, needs no administrator, and never argues with the virus scanner.
rem A copy in another folder, such as the downloaded one, hands over to the one that is installed.
rem   /q              does not wait for a key at the end
rem   /from <folder>  takes the files from a folder instead of the network; for the automatic checks
setlocal DisableDelayedExpansion
set "SYS=%SystemRoot%\System32"
set "PAGE=https://github.com/Pedrohcbx/smooth-mex/releases/latest"
set "FROM=%PAGE%/download"
set "PROTO==https"
set "QUIET="
set "ARGS=%*"
:args
if "%~1"=="" goto ready
if /I "%~1"=="/q" set "QUIET=1"
if /I "%~1"=="/from" (
  set "FROM=file:///%~f2"
  set "PROTO==file"
  shift /1
)
rem From 1 on: a plain shift would move the path of this file, %%0, as well.
shift /1
goto args
:ready
set "FROM=%FROM:\=/%"
if defined SMOOTH_HOME (set "DATA=%SMOOTH_HOME%") else set "DATA=%LOCALAPPDATA%\Smooth"

echo.
echo  Atualizar o Smooth
echo  ------------------
cd /d "%~dp0" || goto folder
set "HOME=%LOCALAPPDATA%\Programs\Smooth"
if /I "%CD%"=="%HOME%" goto here
if not exist "%HOME%\smooth.exe" goto here
if not exist "%HOME%\atualizar-smooth.cmd" goto here
echo  O Smooth instalado fica em outra pasta. Passando para o atualizador de la.
"%HOME%\atualizar-smooth.cmd" %ARGS%
:here
echo  Pasta: %CD%
echo.
if not exist smooth.exe goto missing
if not exist voltar-versao.cmd goto noway

echo  Procurando a ultima versao...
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

echo  Fechando o Smooth. A barra do Windows volta por alguns segundos.
call :stop || goto busy

rem The program from before stays until the next update, together with the settings it understands.
copy /y smooth.exe smooth.anterior.exe >nul || goto unchanged
if exist "%DATA%\config.anterior.toml" del /q "%DATA%\config.anterior.toml"
if exist "%DATA%\config.toml" (
  copy /y "%DATA%\config.toml" "%DATA%\config.anterior.toml" >nul || goto unchanged
)
if not exist smooth.new.exe goto blockedclosed
rem One step: there is no moment without a smooth.exe.
move /y smooth.new.exe smooth.exe >nul || goto unchanged
call :hash smooth.exe
if /I not "%HASH%"=="%NEW%" goto blockedlate

echo  Abrindo a versao nova...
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
for %%f in (atualizar-smooth.cmd voltar-versao.cmd restaurar-barra.cmd) do call :compare %%f
set "CODE=0"
goto end

:back
echo.
call "%~dp0voltar-versao.cmd" /q
if errorlevel 1 (set "CODE=1") else set "CODE=2"
goto end

:current
echo  Voce ja tem a ultima versao.
for %%f in (atualizar-smooth.cmd voltar-versao.cmd restaurar-barra.cmd) do call :compare %%f
set "CODE=0"
goto end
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
echo.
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

rem The scripts are not replaced: this one is running, and the others must stay as somebody has read them.
:compare
call :published %1
call :hash %1
if defined WANT if /I not "%WANT%"=="%HASH%" echo  Ha um %1 diferente em %PAGE%
exit /b 0

rem Ask Smooth to leave, and wait for its guard too: by then the Windows taskbar is back.
:stop
smooth.exe --quit
for /l %%i in (1,1,30) do (
  "%SYS%\tasklist.exe" /FI "USERNAME eq %USERNAME%" /FI "IMAGENAME eq smooth.exe" 2>nul | "%SYS%\find.exe" /I "smooth.exe" >nul || exit /b 0
  "%SYS%\ping.exe" -n 2 127.0.0.1 >nul
)
exit /b 1
