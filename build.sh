#!/bin/bash
# 跨平台编译脚本 (macOS/Linux)

set -e

echo "================================"
echo "文件解压工具 - 编译脚本"
echo "================================"
echo ""

# 检查 Rust 是否安装
if ! command -v cargo &> /dev/null; then
    echo "错误: 未找到 cargo 命令"
    echo "请先安装 Rust: https://rustup.rs/"
    exit 1
fi

echo "Rust 版本:"
rustc --version
cargo --version
echo ""

# 选择编译模式
echo "请选择编译模式:"
echo "1) 开发版本 (debug, 快速编译)"
echo "2) 发布版本 (release, 优化编译)"
echo "3) 所有平台 (交叉编译)"
echo ""
read -p "请输入选项 (1-3): " choice

case $choice in
    1)
        echo ""
        echo "正在编译开发版本..."
        cargo build
        echo ""
        echo "✅ 编译完成!"
        echo "可执行文件: target/debug/extract_files_for_rust"
        echo ""
        echo "运行命令:"
        echo "  ./target/debug/extract_files_for_rust"
        ;;
    2)
        echo ""
        echo "正在编译发布版本..."
        cargo build --release
        echo ""
        echo "✅ 编译完成!"
        echo "可执行文件: target/release/extract_files_for_rust"
        echo ""
        echo "运行命令:"
        echo "  ./target/release/extract_files_for_rust"
        ;;
    3)
        echo ""
        echo "正在进行交叉编译..."
        echo ""
        
        # 当前平台
        echo "1. 编译当前平台版本..."
        cargo build --release
        echo "✅ 当前平台编译完成"
        echo ""
        
        # Windows
        echo "2. 编译 Windows 版本..."
        if rustup target list | grep -q "x86_64-pc-windows-gnu (installed)"; then
            cargo build --release --target x86_64-pc-windows-gnu
            echo "✅ Windows 版本编译完成"
        else
            echo "⚠️  未安装 Windows 目标，跳过"
            echo "   安装命令: rustup target add x86_64-pc-windows-gnu"
        fi
        echo ""
        
        # Linux
        echo "3. 编译 Linux 版本..."
        if rustup target list | grep -q "x86_64-unknown-linux-gnu (installed)"; then
            cargo build --release --target x86_64-unknown-linux-gnu
            echo "✅ Linux 版本编译完成"
        else
            echo "⚠️  未安装 Linux 目标，跳过"
            echo "   安装命令: rustup target add x86_64-unknown-linux-gnu"
        fi
        echo ""
        
        echo "================================"
        echo "✅ 所有编译完成!"
        echo "================================"
        echo ""
        echo "编译产物:"
        ls -lh target/release/extract_files_for_rust 2>/dev/null || true
        ls -lh target/x86_64-pc-windows-gnu/release/extract_files_for_rust.exe 2>/dev/null || true
        ls -lh target/x86_64-unknown-linux-gnu/release/extract_files_for_rust 2>/dev/null || true
        ;;
    *)
        echo "无效的选项"
        exit 1
        ;;
esac

echo ""
echo "================================"
echo "编译完成!"
echo "================================"

