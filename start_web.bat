@echo off
chcp 65001 > nul
echo ========================================
echo   大时钟 Web 界面启动器
echo   版本: L5.3
echo ========================================
echo.

:: 检查 cargo 是否安装
where cargo >nul 2>&1
if %errorlevel% neq 0 (
    echo [错误] 未找到 cargo，请先安装 Rust
    echo 下载地址: https://rustup.rs
    pause
    exit /b 1
)

:: 检查 web 目录是否存在
if not exist "web\index.html" (
    echo [错误] 未找到 web\index.html
    echo 请确保在项目根目录运行此脚本
    pause
    exit /b 1
)

echo [1/2] 编译项目 (debug 模式)...
cargo build --bin da_clock
if %errorlevel% neq 0 (
    echo [错误] 编译失败
    pause
    exit /b 1
)

echo.
echo [2/2] 启动 Web 服务器...
echo.
echo ========================================
echo   访问地址: http://127.0.0.1:3030
echo   按 Ctrl+C 停止服务器
echo ========================================
echo.

:: 启动服务器 (使用 serve 命令)
cargo run --bin da_clock -- serve 3030

pause
