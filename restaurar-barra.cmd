@echo off
rem Brings the Windows taskbar back without any help from smooth.exe, which may be broken or gone.
rem Ends Smooth together with its guard, and starts Explorer anew. Needs no administrator.
setlocal
set "SYS=%SystemRoot%\System32"

echo.
echo  Restaurar a barra de tarefas do Windows
echo  ---------------------------------------
echo  Fecha o Smooth, se estiver aberto, e reinicia o Explorer.
echo  Janelas de pastas abertas serao fechadas. Os outros programas continuam.
echo.

"%SYS%\taskkill.exe" /F /IM smooth.exe >nul 2>&1
if errorlevel 1 (echo  O Smooth nao estava aberto.) else (echo  Smooth encerrado.)

"%SYS%\taskkill.exe" /F /IM explorer.exe >nul 2>&1
rem Windows often starts it again by itself. A second one would only open a folder.
"%SYS%\ping.exe" -n 4 127.0.0.1 >nul
"%SYS%\tasklist.exe" /FI "USERNAME eq %USERNAME%" /FI "IMAGENAME eq explorer.exe" 2>nul | "%SYS%\find.exe" /I "explorer.exe" >nul
if errorlevel 1 start "" "%SystemRoot%\explorer.exe"
echo  Explorer reiniciado.

echo.
echo  Se a barra so aparece quando o mouse encosta na borda da tela:
echo    Configuracoes, Personalizacao, Barra de tarefas,
echo    Comportamentos da barra de tarefas,
echo    e desmarque "Ocultar automaticamente a barra de tarefas".
echo.
if /I not "%~1"=="/q" pause
