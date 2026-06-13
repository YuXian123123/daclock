@echo off
chcp 65001 > nul
echo ========================================
echo   大时钟 Web 界面 (快速启动)
echo ========================================
echo.
echo 访问地址: http://127.0.0.1:3030
echo 按 Ctrl+C 停止服务器
echo.
cargo run --bin da_clock -- serve 3030
