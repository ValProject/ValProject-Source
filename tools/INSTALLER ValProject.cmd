@echo off
setlocal
title Mise a jour ValProject
chcp 65001 >nul
powershell.exe -NoLogo -NoProfile -STA -ExecutionPolicy Bypass -File "%~dp0Installer-version-validee.ps1" -Validee
set "valproject_install_exit=%errorlevel%"
echo.
if "%valproject_install_exit%"=="0" (
  echo ValProject est a jour. Ouvrez-le avec son raccourci ou depuis le dossier indique.
) else (
  echo Installation interrompue. Consultez le message et le journal indiques ci-dessus.
)
echo.
pause
exit /b %valproject_install_exit%
