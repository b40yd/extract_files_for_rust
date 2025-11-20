# 文件解压工具 (Extract Files for Rust)

一个使用 Rust 和 iced GUI 框架开发的现代化图形界面解压工具。

## 功能特性

✨ **核心功能**
- 🗂️ 支持单个文件解压
- 📦 支持批量文件解压
- 📁 支持解压指定目录下的所有压缩文件（递归扫描所有子目录）
- 🎯 支持自定义目标解压路径
- 📊 实时显示解压结果和状态
- 🧹 一键清除选择的文件和目录
- 🗑️ 一键清除解压结果列表

🗜️ **支持的压缩格式**
- ZIP (`.zip`)
- TAR (`.tar`)
- TAR.GZ (`.tar.gz`, `.tgz`)
- TAR.BZ2 (`.tar.bz2`, `.tbz2`)
- GZIP (`.gz`)
- BZIP2 (`.bz2`)

## 跨平台支持

✅ **支持的平台**
- 🪟 Windows (x86_64)
- 🐧 Linux (x86_64)
- 🍎 macOS (x86_64)

## 快速开始

### 使用编译脚本（推荐）

**macOS/Linux:**
```bash
chmod +x build.sh
./build.sh
```

**Windows:**
```cmd
build.bat
```

### 手动编译

#### 前置要求

- Rust 1.70 或更高版本
- Cargo 包管理器
- 中文字体（Linux 用户可能需要安装，详见 [FONT_SUPPORT.md](FONT_SUPPORT.md)）

#### 编译

```bash
# 开发版本
cargo build

# 发布版本（优化编译）
cargo build --release
```

#### 运行

**macOS/Linux:**
```bash
# 开发版本
cargo run

# 发布版本
./target/release/extract_files_for_rust
```

**Windows:**
```cmd
REM 开发版本
cargo run

REM 发布版本
target\release\extract_files_for_rust.exe
```

### 详细编译指南

查看 [BUILD.md](BUILD.md) 获取详细的跨平台编译指南，包括：
- 各平台的依赖安装
- 交叉编译说明
- 常见问题解决
- GitHub Actions 自动化构建

## 使用说明

### 界面操作

1. **选择文件**
   - 点击 "选择单个文件" 按钮选择一个压缩文件
   - 点击 "选择多个文件" 按钮批量选择多个压缩文件
   - 点击 "清除选择" 清空当前选择的文件和目录

2. **选择目录**
   - 点击 "选择源目录" 选择包含压缩文件的目录（工具会自动递归扫描该目录及所有子目录下的压缩文件）
   - 点击 "选择目标目录" 指定解压到的目标路径（如不选择，默认解压到当前目录）

3. **开始解压**
   - 选择好文件或目录后，点击 "开始解压" 按钮
   - 界面会实时显示解压进度和结果
   - 成功的文件显示为绿色 ✓
   - 失败的文件显示为红色 ✗

4. **清除结果**
   - 点击解压结果区域的 "清除结果" 按钮可以清空解压结果列表

### 使用场景

**场景 1: 解压单个文件**
1. 点击 "选择单个文件"
2. 选择要解压的文件
3. （可选）点击 "选择目标目录" 指定解压位置
4. 点击 "开始解压"

**场景 2: 批量解压多个文件**
1. 点击 "选择多个文件"
2. 按住 Ctrl/Cmd 选择多个文件
3. （可选）点击 "选择目标目录" 指定解压位置
4. 点击 "开始解压"

**场景 3: 解压整个目录**
1. 点击 "选择源目录"
2. 选择包含压缩文件的目录
3. （可选）点击 "选择目标目录" 指定解压位置
4. 点击 "开始解压"

## 技术栈

- **GUI 框架**: [iced](https://github.com/iced-rs/iced) - 跨平台的 Rust GUI 框架
- **解压库**:
  - `zip` - ZIP 文件处理
  - `tar` - TAR 归档处理
  - `flate2` - GZIP 压缩处理
  - `bzip2` - BZIP2 压缩处理
- **文件对话框**: `rfd` - 原生文件选择对话框
- **目录遍历**: `walkdir` - 递归目录遍历

## 项目结构

```
extract_files_for_rust/
├── Cargo.toml          # 项目配置和依赖
├── src/
│   └── main.rs         # 主程序源代码
├── README.md           # 项目说明文档
└── target/             # 编译输出目录
```

## 许可证

MIT License

## 贡献

欢迎提交 Issue 和 Pull Request！

