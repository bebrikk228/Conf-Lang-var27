@echo off
setlocal

if "%~1"=="build" (
  cargo build --release
  exit /b %ERRORLEVEL%
)

if "%~1"=="test" (
  cargo test
  exit /b %ERRORLEVEL%
)

cargo run -- %*
exit /b %ERRORLEVEL%