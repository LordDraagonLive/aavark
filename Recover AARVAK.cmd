@echo off
setlocal
echo Close AARVAK first. Rollback keeps current Galaxy data and pauses updates.
choice /M "Switch to the previous verified installation"
if not "%errorlevel%"=="1" exit /b
"%LOCALAPPDATA%\Programs\Python\Python312\python.exe" -E -s -B "%~dp0tools\aarvak_launcher.py" --rollback
if errorlevel 1 pause
