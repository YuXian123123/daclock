#!/usr/bin/env python3
"""
模型服务测试脚本

用于测试常驻模型服务的基本功能
"""

import json
import subprocess
import sys
import time
import os

def test_model_server():
    """测试模型服务"""
    # 启动模型服务
    print("启动模型服务...")
    server_process = subprocess.Popen(
        [sys.executable, "model_server.py", "--preload-model"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        bufsize=1,
        cwd="."
    )

    # 等待服务启动
    time.sleep(2)

    try:
        # 发送状态查询命令
        print("查询服务状态...")
        server_process.stdin.write(json.dumps({"action": "status"}) + "\n")
        server_process.stdin.flush()

        # 读取响应
        response = server_process.stdout.readline()
        if response:
            status_result = json.loads(response.strip())
            print(f"服务状态: {status_result}")
        else:
            print("未收到状态响应")

        # 发送生成请求
        print("发送生成请求...")
        request_data = {
            "action": "generate",
            "request": {
                "prompt": "A beautiful sunset over the ocean",
                "output_path": "test_output.mp4",
                "num_frames": 8,
                "num_inference_steps": 10
            }
        }
        server_process.stdin.write(json.dumps(request_data) + "\n")
        server_process.stdin.flush()

        # 读取生成响应（设置超时）
        start_time = time.time()
        response = None
        while time.time() - start_time < 30:  # 30秒超时
            if server_process.poll() is not None:
                # 进程已退出
                break
            response = server_process.stdout.readline()
            if response:
                break
            time.sleep(0.1)

        if response:
            generate_result = json.loads(response.strip())
            print(f"生成结果: {generate_result}")
        else:
            print("生成请求超时或未收到响应")

        # 发送退出命令
        print("发送退出命令...")
        server_process.stdin.write(json.dumps({"action": "quit"}) + "\n")
        server_process.stdin.flush()

    except Exception as e:
        print(f"测试过程中出错: {e}")
    finally:
        # 等待进程结束
        try:
            server_process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            server_process.kill()
            server_process.wait()

        # 打印stderr输出
        stderr_output = server_process.stderr.read()
        if stderr_output:
            print("服务stderr输出:")
            print(stderr_output)

if __name__ == "__main__":
    test_model_server()