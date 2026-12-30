@echo off
setlocal
set "WAV_PATH=%~1"
if "%WAV_PATH%"=="" set "WAV_PATH=%~dp0storage\songs\roots_reggae_anthem\v1\final_master.wav"
if not exist "%WAV_PATH%" exit /b 1
start "" /b powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -Command "$p = '%WAV_PATH%'; if (Test-Path $p) { $sp = New-Object System.Media.SoundPlayer $p; $sp.PlaySync() }"
exit /b 0
