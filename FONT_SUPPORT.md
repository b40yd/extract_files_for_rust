# 中文字体支持说明

## 字体配置

应用程序已配置为根据不同操作系统自动选择合适的中文字体：

### macOS
- **默认字体**: PingFang SC（苹方-简）
- 这是 macOS 系统自带的中文字体，无需额外安装

### Windows
- **默认字体**: Microsoft YaHei（微软雅黑）
- 这是 Windows 系统自带的中文字体，无需额外安装

### Linux
- **默认字体**: Noto Sans CJK SC
- 大多数 Linux 发行版需要手动安装

## Linux 字体安装

如果在 Linux 上中文显示为方块或乱码，请安装中文字体：

### Ubuntu/Debian
```bash
sudo apt-get update
sudo apt-get install fonts-noto-cjk
```

### Fedora/RHEL/CentOS
```bash
sudo dnf install google-noto-sans-cjk-fonts
```

### Arch Linux
```bash
sudo pacman -S noto-fonts-cjk
```

### 其他发行版
可以安装任何中文字体，常见选择：
- Noto Sans CJK
- WenQuanYi Micro Hei（文泉驿微米黑）
- WenQuanYi Zen Hei（文泉驿正黑）

## 验证字体

安装字体后，可以使用以下命令验证：

```bash
# 列出系统中的中文字体
fc-list :lang=zh
```

## 自定义字体

如果想使用其他字体，可以修改 `src/main.rs` 中的字体配置：

```rust
// 修改对应平台的字体名称
#[cfg(target_os = "linux")]
const CHINESE_FONT: Font = Font::with_name("你的字体名称");
```

## 字体回退

如果指定的字体不存在，iced 会自动使用系统默认字体。大多数现代操作系统的默认字体都支持中文显示。

## 常见问题

### Q: 为什么中文显示为方块？
A: 这通常是因为系统没有安装中文字体。请按照上述说明安装字体。

### Q: 可以使用自定义字体文件吗？
A: 可以，但需要修改代码以加载字体文件。iced 支持从文件加载字体。

### Q: 字体太小/太大怎么办？
A: 可以在界面代码中调整 `.size()` 参数来改变字体大小。

## 技术细节

应用程序使用 iced 框架的字体系统：
- 通过 `Font::with_name()` 指定字体名称
- 使用条件编译 `#[cfg(target_os = "...")]` 为不同平台选择字体
- 字体名称必须与系统中安装的字体名称完全匹配

## 测试

编译并运行应用程序后，界面上的所有中文文本应该能正常显示：
- 标题："文件解压工具"
- 按钮："选择单个文件"、"选择多个文件"等
- 状态消息
- 解压结果

如果中文显示正常，说明字体配置成功！

