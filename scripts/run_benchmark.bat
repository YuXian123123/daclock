@echo off
REM Windows批量基准测试脚本

setlocal enabledelayedexpansion

set PROJECT_ROOT=%~dp0..
set RESULT_DIR=%PROJECT_ROOT%\benchmark_results
set TIMESTAMP=%date:~0,4%%date:~5,2%%date:~8,2%_%time:~0,2%%time:~3,2%%time:~6,2%
set TIMESTAMP=%TIMESTAMP: =0%

if not exist "%RESULT_DIR%" mkdir "%RESULT_DIR%"

echo ========================================
echo   视频生成基准测试
echo   时间: %TIMESTAMP%
echo ========================================

REM 测试用例
set N1=A serene mountain lake at sunset, cinematic, 4k
set A1=A cat playing with a ball of yarn, slow motion
set A2=A butterfly landing on a flower in a meadow
set C1=A bustling city street at night, neon lights, cyberpunk style
set C2=Ocean waves crashing on a rocky shore, golden hour

REM 运行测试
for %%i in (N1 A1 A2 C1 C2) do (
    echo.
    echo [%%i] 测试开始
    call set PROMPT=%%%%i%%
    echo     提示词: !PROMPT!

    set OUTPUT=%RESULT_DIR%\%%i_%TIMESTAMP%.mp4

    python "%PROJECT_ROOT%\scripts\python\inference.py" ^
        --prompt "!PROMPT!" ^
        --output "!OUTPUT!" ^
        --frames 16 ^
        --steps 20 ^
        --model THUDM/CogVideoX-2b ^
        --seed 42

    echo     输出: !OUTPUT!
)

echo.
echo ========================================
echo   基准测试完成
echo   结果目录: %RESULT_DIR%
echo ========================================

pause
