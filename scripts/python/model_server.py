#!/usr/bin/env python3
"""
大时钟视频生成 - 常驻模型服务

实现模型预加载和常驻内存，通过IPC接收推理请求，
避免每次推理都重新加载模型，显著提升响应速度。

目标：
- 首次加载：20-25秒
- 后续推理：几乎0秒加载
"""

import os
import sys
import json
import time
import argparse
import threading
from pathlib import Path
from queue import Queue, Empty

# 设置环境变量优化
os.environ["TOKENIZERS_PARALLELISM"] = "false"

# 全局模型缓存
_model_cache = {}
_model_lock = threading.Lock()

class ModelServer:
    def __init__(self):
        self.pipeline = None
        self.model_loaded = False
        self.request_queue = Queue()
        self.response_queue = Queue()

    def load_pipeline(self, model_name="THUDM/CogVideoX-2b", use_cpu_offload=None):
        """
        加载视频生成管线到内存中

        Args:
            model_name: 模型名称
            use_cpu_offload: 是否使用CPU卸载 (None=自动判断)
        """
        global _model_cache

        with _model_lock:
            cache_key = f"{model_name}_{use_cpu_offload}"

            if cache_key in _model_cache:
                print(f"[INFO] 使用缓存模型: {model_name}", file=sys.stderr)
                self.pipeline = _model_cache[cache_key]
                self.model_loaded = True
                return {"status": "model_already_loaded"}

            try:
                import torch
                from diffusers import CogVideoXPipeline
                from diffusers.utils import export_to_video

                print(f"[INFO] 加载模型到内存: {model_name}", file=sys.stderr)

                dtype = torch.float16 if torch.cuda.is_available() else torch.float32

                # 加载管线
                pipeline = CogVideoXPipeline.from_pretrained(
                    model_name,
                    torch_dtype=dtype,
                )

                # 优化配置
                if torch.cuda.is_available():
                    if use_cpu_offload is None:
                        # 自动判断
                        gpu_memory = torch.cuda.get_device_properties(0).total_memory / 1024**3
                        use_cpu_offload = gpu_memory < 16

                    if use_cpu_offload:
                        # CPU卸载模式
                        print("[INFO] 启用CPU卸载模式", file=sys.stderr)
                        pipeline.enable_model_cpu_offload()
                    else:
                        # 全GPU模式（更快）
                        print("[INFO] 全GPU模式", file=sys.stderr)
                        pipeline.to("cuda")
                else:
                    # CPU模式
                    print("[INFO] CPU模式（速度较慢）", file=sys.stderr)

                # VAE分块处理（内存优化）
                pipeline.vae.enable_tiling()

                # 缓存模型
                _model_cache[cache_key] = pipeline
                self.pipeline = pipeline
                self.model_loaded = True

                return {"status": "model_loaded"}

            except Exception as e:
                print(f"[ERROR] 模型加载失败: {e}", file=sys.stderr)
                return {"status": "error", "message": str(e)}

    def generate_video(self, request_data):
        """
        执行视频生成推理

        Args:
            request_data: 推理请求数据
        """
        if not self.model_loaded or self.pipeline is None:
            return {"status": "error", "message": "模型未加载"}

        try:
            # 解析请求参数
            prompt = request_data.get("prompt", "")
            output_path = request_data.get("output_path", "output.mp4")
            num_frames = request_data.get("num_frames", 16)
            num_inference_steps = request_data.get("num_inference_steps", 20)
            guidance_scale = request_data.get("guidance_scale", 7.0)
            fps = request_data.get("fps", 8)
            seed = request_data.get("seed", None)

            import torch
            from diffusers.utils import export_to_video

            # 设置随机种子
            if seed is not None:
                generator = torch.Generator(device="cuda" if torch.cuda.is_available() else "cpu")
                generator.manual_seed(seed)
            else:
                generator = None

            print(f"[INFO] 开始生成: {prompt[:50]}...", file=sys.stderr)
            print(f"[INFO] 参数: {num_frames}帧, {num_inference_steps}步", file=sys.stderr)

            start_time = time.time()

            # 生成视频
            video = self.pipeline(
                prompt=prompt,
                num_frames=num_frames,
                num_inference_steps=num_inference_steps,
                guidance_scale=guidance_scale,
                generator=generator,
            ).frames[0]

            generation_time = time.time() - start_time

            # 导出视频
            export_to_video(video, output_path, fps=fps)

            # 计算指标
            result = {
                "status": "success",
                "output_path": output_path,
                "num_frames": num_frames,
                "generation_time": round(generation_time, 2),
                "fps_achieved": round(num_frames / generation_time, 2),
            }

            print(f"[INFO] 生成完成: {generation_time:.2f}秒", file=sys.stderr)

            return result

        except Exception as e:
            print(f"[ERROR] 视频生成失败: {e}", file=sys.stderr)
            return {"status": "error", "message": str(e)}

    def handle_request(self, command):
        """处理单个请求"""
        try:
            if command["action"] == "load_model":
                result = self.load_pipeline(
                    command.get("model_name", "THUDM/CogVideoX-2b"),
                    command.get("use_cpu_offload")
                )
            elif command["action"] == "generate":
                result = self.generate_video(command["request"])
            elif command["action"] == "status":
                result = {
                    "status": "success",
                    "model_loaded": self.model_loaded,
                    "cache_size": len(_model_cache)
                }
            elif command["action"] == "quit":
                result = {"status": "success", "message": "服务即将退出"}
                return result
            else:
                result = {"status": "error", "message": "未知命令"}

            return result
        except Exception as e:
            print(f"[ERROR] 处理请求时出错: {e}", file=sys.stderr)
            return {"status": "error", "message": str(e)}

    def run(self):
        """运行服务主循环"""
        print("[INFO] 模型服务已启动，等待命令...", file=sys.stderr)

        try:
            while True:
                # 从stdin读取命令
                line = sys.stdin.readline()
                if not line:
                    break

                line = line.strip()
                if not line:
                    continue

                try:
                    command = json.loads(line)
                    result = self.handle_request(command)

                    # 输出结果到stdout
                    print(json.dumps(result), flush=True)

                    # 如果收到退出命令，则退出
                    if command.get("action") == "quit":
                        break

                except json.JSONDecodeError as e:
                    error_result = {"status": "error", "message": f"JSON解析错误: {str(e)}"}
                    print(json.dumps(error_result), flush=True)
                except Exception as e:
                    error_result = {"status": "error", "message": f"处理命令时出错: {str(e)}"}
                    print(json.dumps(error_result), flush=True)

        except KeyboardInterrupt:
            print("[INFO] 收到中断信号，正在退出...", file=sys.stderr)
        except Exception as e:
            print(f"[ERROR] 服务运行出错: {e}", file=sys.stderr)
        finally:
            print("[INFO] 模型服务已停止", file=sys.stderr)

def main():
    parser = argparse.ArgumentParser(description="大时钟视频生成 - 常驻模型服务")
    parser.add_argument("--preload-model", action="store_true", help="启动时预加载模型")
    parser.add_argument("--model", type=str, default="THUDM/CogVideoX-2b", help="模型名称")
    parser.add_argument("--no-cpu-offload", action="store_true", help="禁用CPU卸载（全GPU模式）")

    args = parser.parse_args()

    # 检查GPU
    try:
        import torch
        if torch.cuda.is_available():
            gpu_name = torch.cuda.get_device_name(0)
            gpu_memory = torch.cuda.get_device_properties(0).total_memory / 1024**3
            print(f"[INFO] GPU检测: {gpu_name}, 显存: {gpu_memory:.1f}GB", file=sys.stderr)
        else:
            print("[INFO] 未检测到GPU，使用CPU模式", file=sys.stderr)
    except Exception as e:
        print(f"[WARN] GPU检测失败: {e}", file=sys.stderr)

    # 启动服务
    server = ModelServer()

    # 如果指定了预加载模型，则在启动时加载
    if args.preload_model:
        use_cpu_offload = not args.no_cpu_offload if args.no_cpu_offload else None
        load_result = server.load_pipeline(args.model, use_cpu_offload=use_cpu_offload)
        if load_result["status"] == "error":
            print(f"[ERROR] 预加载模型失败: {load_result['message']}", file=sys.stderr)
            sys.exit(1)
        else:
            print("[INFO] 模型预加载完成", file=sys.stderr)

    # 运行服务主循环
    server.run()

if __name__ == "__main__":
    main()