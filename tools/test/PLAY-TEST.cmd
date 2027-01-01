@echo off
rem Starts this test version with a save of its own, beside this file. Your real one is not touched.
set "XDG_DATA_HOME=%~dp0save\share"
set "XDG_CONFIG_HOME=%~dp0save\config"
set "XDG_STATE_HOME=%~dp0save\state"
cd /d "%~dp0"
start "" backup.exe
