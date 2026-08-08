#!/usr/bin/env python3

"""Lab1 阶段的 benchmark 回归:parse-only。

对 `benchmarks/` 下每个 .java 文件执行 `tiger <file>`,退出码 0 即通过
(含 Monster 系列大文件,验证大文件解析不爆栈、不超时)。

用法:
    cargo build --release
    python3 test_all.py

进入 Lab4/5 后,本脚本将恢复 Java 版"编译 → 运行 → diff"的完整回归:
先 `java <file>` 得到黄金输出,再用 `tiger -codegen x64 -alloc linear
-trace ssa.inline -o <out> <file>` 编译并运行、与黄金输出逐字节比对。
"""

import os
import subprocess
import sys
import time

# 可用环境变量 TIGER_BIN 覆盖(默认 ../target/release/tiger)
TIGER_BIN = os.environ.get("TIGER_BIN", "../target/release/tiger")
TIMEOUT_SECONDS = 120


def get_all_java_sources(directory="."):
    java_files = []
    for root, _dirs, files in os.walk(directory):
        for cur_file in files:
            if cur_file.endswith(".java"):
                java_files.append(os.path.join(root, cur_file))
    return sorted(java_files)


def main():
    files = get_all_java_sources(".")
    total = len(files)
    ok = 0
    compile_failed = []
    failed_ms = 0
    ok_ms = 0.0

    print(f"all files = {total}")

    for f in files:
        print(f"testing the file: {f}")
        start = time.time()
        try:
            result = subprocess.run([TIGER_BIN, f],
                                    capture_output=True, text=True,
                                    timeout=TIMEOUT_SECONDS)
        except subprocess.TimeoutExpired:
            elapsed = time.time() - start
            compile_failed.append((f, f"timeout after {elapsed:.1f}s"))
            continue
        except Exception as e:
            compile_failed.append((f, str(e)))
            continue

        elapsed = time.time() - start
        if result.returncode != 0:
            print(f"\033[31mTiger compile failed: {result.returncode}\033[0m")
            print(result.stderr.strip())
            compile_failed.append((f, result.stderr.strip()))
        else:
            ok += 1
            ok_ms += elapsed
            print(f"tiger compile succeeds ({elapsed:.2f}s)")

    print(f"\nSummary:\n"
          f"total: {total}\n"
          f"OK: {ok}\n"
          f"compile failed: {len(compile_failed)}\n"
          f"run failed: 0\n"
          f"result wrong: 0\n")

    if compile_failed:
        print("compile failed:")
        for f, err in compile_failed:
            print(f"{f}: {err}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
