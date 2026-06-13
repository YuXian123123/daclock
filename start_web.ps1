#!/usr/bin/env pwsh
# 大时钟 Web 界面启动器
# 版本: L5.3

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  大时钟 Web 界面启动器" -ForegroundColor Cyan
Write-Host "  版本: L5.3" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# 检查 cargo 是否安装
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "[错误] 未找到 cargo，请先安装 Rust" -ForegroundColor Red
    Write-Host "下载地址: https://rustup.rs" -ForegroundColor Yellow
    Read-Host "按回车键退出"
    exit 1
}

# 检查 web 目录是否存在
if (-not (Test-Path "web\index.html")) {
    Write-Host "[错误] 未找到 web\index.html" -ForegroundColor Red
    Write-Host "请确保在项目根目录运行此脚本" -ForegroundColor Yellow
    Read-Host "按回车键退出"
    exit 1
}

Write-Host "[1/2] 编译项目 (debug 模式)..." -ForegroundColor Yellow
cargo build --bin da_clock
if ($LASTEXITCODE -ne 0) {
    Write-Host "[错误] 编译失败" -ForegroundColor Red
    Read-Host "按回车键退出"
    exit 1
}

Write-Host ""
Write-Host "[2/2] 启动 Web 服务器..." -ForegroundColor Yellow
Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "  访问地址: " -NoNewline -ForegroundColor Green
Write-Host "http://127.0.0.1:3030" -ForegroundColor Cyan
Write-Host "  按 Ctrl+C 停止服务器" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""

# 启动服务器
cargo run --bin da_clock -- serve 3030
