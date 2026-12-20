@echo off
setlocal
"%LOCALAPPDATA%\Programs\Python\Python312\python.exe" -E -s -B "%~dp0tools\aarvak_launcher.py"
if errorlevel 1 pause
