@echo off
rem Undoes the last update: the smooth.exe from before, and the settings it understands. Uses no network.
rem   /q  does not wait for a key at the end
setlocal DisableDelayedExpansion
set "SYS=%SystemRoot%\System32"
if defined SMOOTH_HOME (set "DATA=%SMOOTH_HOME%") else set "DATA=%LOCALAPPDATA%\Smooth"
set "CODE=1"

echo.
echo  Voltar para a versao anterior do Smooth
echo  ---------------------------------------
cd /d "%~dp0" || goto end
if not exist smooth.anterior.exe (
  echo  Nao ha versao anterior guardada nesta pasta. Nada mudou.
  goto end
)
echo  Ajustes feitos depois da atualizacao se perdem.
if exist smooth.exe smooth.exe --quit
for /l %%i in (1,1,30) do (
  "%SYS%\tasklist.exe" /FI "USERNAME eq %USERNAME%" /FI "IMAGENAME eq smooth.exe" 2>nul | "%SYS%\find.exe" /I "smooth.exe" >nul || goto closed
  "%SYS%\ping.exe" -n 2 127.0.0.1 >nul
)
rem A version that does not work may not answer either. The taskbar is given back by the start below.
echo  O Smooth nao respondeu. Encerrando.
"%SYS%\taskkill.exe" /F /FI "USERNAME eq %USERNAME%" /IM smooth.exe >nul 2>&1
"%SYS%\ping.exe" -n 3 127.0.0.1 >nul
:closed
move /y smooth.anterior.exe smooth.exe >nul
if errorlevel 1 (
  echo  Nao consegui trocar o arquivo. Se a barra sumiu, abra o restaurar-barra.cmd.
  goto end
)
if exist companion.anterior (
  if exist companion rmdir /s /q companion
  move companion.anterior companion >nul
)
if exist "%DATA%\config.anterior.toml" move /y "%DATA%\config.anterior.toml" "%DATA%\config.toml" >nul
if errorlevel 1 echo  O programa voltou, mas as configuracoes nao. Elas estao em "%DATA%\config.anterior.toml".
start "" smooth.exe
echo  Pronto. A versao anterior esta aberta.
set "CODE=0"
:end
echo.
if /I not "%~1"=="/q" pause
exit /b %CODE%
