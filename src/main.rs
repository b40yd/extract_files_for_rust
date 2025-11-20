use iced::{
    widget::{button, column, container, progress_bar, row, scrollable, text, Column},
    Alignment, Application, Command, Element, Font, Length, Settings, Size,
};
use std::path::PathBuf;

// 根据操作系统选择合适的中文字体
#[cfg(target_os = "macos")]
const CHINESE_FONT: Font = Font::with_name("PingFang SC");

#[cfg(target_os = "windows")]
const CHINESE_FONT: Font = Font::with_name("Microsoft YaHei");

#[cfg(target_os = "linux")]
const CHINESE_FONT: Font = Font::with_name("Noto Sans CJK SC");

fn main() -> iced::Result {
    ExtractorApp::run(Settings {
        window: iced::window::Settings {
            size: Size::new(1000.0, 700.0),
            ..Default::default()
        },
        default_font: CHINESE_FONT,
        ..Default::default()
    })
}

// 应用状态
#[derive(Debug, Default)]
struct ExtractorApp {
    // 选中的文件列表
    selected_files: Vec<PathBuf>,
    // 源目录
    source_directory: Option<PathBuf>,
    // 目标目录
    target_directory: Option<PathBuf>,
    // 状态消息
    status_message: String,
    // 处理中的文件
    processing: bool,
    // 处理结果
    results: Vec<ExtractionResult>,
    // 当前进度（0.0 - 1.0）
    progress: f32,
    // 当前处理的文件索引
    current_file_index: usize,
    // 总文件数
    total_files: usize,
}

// 解压结果
#[derive(Debug, Clone)]
struct ExtractionResult {
    file_name: String,
    success: bool,
    message: String,
}

// 消息类型
#[derive(Debug, Clone)]
enum Message {
    // 选择单个文件
    SelectFile,
    // 选择多个文件
    SelectFiles,
    // 选择源目录
    SelectSourceDirectory,
    // 选择目标目录
    SelectTargetDirectory,
    // 开始解压
    StartExtraction,
    // 清除选择
    ClearSelection,
    // 清除解压结果
    ClearResults,
    // 单个文件解压完成
    FileExtracted(ExtractionResult),
}

impl Application for ExtractorApp {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = iced::Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        (
            Self {
                selected_files: Vec::new(),
                source_directory: None,
                target_directory: None,
                status_message: "就绪".to_string(),
                processing: false,
                results: Vec::new(),
                progress: 0.0,
                current_file_index: 0,
                total_files: 0,
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "文件解压工具".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::SelectFile => {
                if let Some(file) = rfd::FileDialog::new()
                    .add_filter("压缩文件", &["zip", "tar", "gz", "bz2", "tgz", "tbz2"])
                    .pick_file()
                {
                    self.selected_files = vec![file];
                    self.status_message = format!("已选择 1 个文件");
                }
                Command::none()
            }
            Message::SelectFiles => {
                let files = rfd::FileDialog::new()
                    .add_filter("压缩文件", &["zip", "tar", "gz", "bz2", "tgz", "tbz2"])
                    .pick_files();

                if let Some(files) = files {
                    let count = files.len();
                    self.selected_files = files;
                    self.status_message = format!("已选择 {} 个文件", count);
                }
                Command::none()
            }
            Message::SelectSourceDirectory => {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    // 扫描目录中的压缩文件
                    let archives = scan_directory_for_archives(&dir);
                    let count = archives.len();

                    if count > 0 {
                        self.source_directory = Some(dir);
                        self.status_message = format!("已选择文件夹，找到 {} 个压缩文件（含子目录）", count);
                    } else {
                        self.status_message = "所选文件夹中没有找到压缩文件".to_string();
                    }
                }
                Command::none()
            }
            Message::SelectTargetDirectory => {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    self.target_directory = Some(dir);
                    self.status_message = "已选择目标目录".to_string();
                }
                Command::none()
            }
            Message::StartExtraction => {
                // 检查是否选择了目标目录
                if self.target_directory.is_none() {
                    self.status_message = "错误: 请先选择目标目录！".to_string();
                    return Command::none();
                }

                self.processing = true;
                self.results.clear();
                self.progress = 0.0;
                self.current_file_index = 0;

                // 目标目录必须存在
                let target_dir = self.target_directory.clone().unwrap();

                let mut files_to_extract = self.selected_files.clone();

                // 如果选择了源目录，扫描目录中的所有压缩文件
                if let Some(source_dir) = &self.source_directory {
                    files_to_extract.extend(scan_directory_for_archives(source_dir));
                }

                self.total_files = files_to_extract.len();

                // 为每个文件创建一个异步命令
                let commands: Vec<Command<Message>> = files_to_extract
                    .into_iter()
                    .enumerate()
                    .map(|(index, file)| {
                        let target_dir = target_dir.clone();
                        let total = self.total_files;
                        Command::perform(
                            extract_single_file_async(file, target_dir, index + 1, total),
                            Message::FileExtracted
                        )
                    })
                    .collect();

                // 批量执行所有命令
                Command::batch(commands)
            }
            Message::ClearSelection => {
                self.selected_files.clear();
                self.source_directory = None;
                self.status_message = "已清除选择的文件和文件夹".to_string();
                Command::none()
            }
            Message::ClearResults => {
                self.results.clear();
                self.status_message = "已清除解压结果".to_string();
                self.progress = 0.0;
                self.current_file_index = 0;
                self.total_files = 0;
                Command::none()
            }
            Message::FileExtracted(result) => {
                self.results.push(result);
                self.current_file_index = self.results.len();
                self.progress = if self.total_files > 0 {
                    self.current_file_index as f32 / self.total_files as f32
                } else {
                    0.0
                };
                self.status_message = format!("正在解压: {}/{}", self.current_file_index, self.total_files);

                // 如果所有文件都解压完成，更新状态
                if self.current_file_index >= self.total_files {
                    self.processing = false;
                    let success_count = self.results.iter().filter(|r| r.success).count();
                    self.status_message = format!(
                        "解压完成: {}/{} 成功",
                        success_count, self.total_files
                    );
                    self.progress = 1.0;
                }

                Command::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        // ========== 标题栏 ==========
        let title = text("文件解压工具")
            .size(28);

        // ========== 左侧：操作区域 ==========

        // 步骤 1: 选择文件
        let step1_title = text("步骤 1: 选择文件").size(18);
        let file_buttons = column![
            button("📄 选择单个文件").on_press(Message::SelectFile),
            button("📑 选择多个文件").on_press(Message::SelectFiles),
            button("📁 选择文件夹（含子目录）").on_press(Message::SelectSourceDirectory),
            button("🗑️ 清除选择").on_press(Message::ClearSelection),
        ]
        .spacing(8)
        .width(Length::Fill);

        // 步骤 2: 选择目标目录
        let step2_title = text("步骤 2: 选择目标目录").size(18);
        let target_dir_display = if let Some(target_dir) = &self.target_directory {
            text(format!("📂 {}", target_dir.display())).size(13)
        } else {
            text("⚠️ 未选择（必须选择）").size(13)
        };

        let directory_section = column![
            button("📂 选择目标目录").on_press(Message::SelectTargetDirectory),
            target_dir_display,
        ]
        .spacing(8)
        .width(Length::Fill);

        // 步骤 3: 开始解压
        let step3_title = text("步骤 3: 开始解压").size(18);
        let extract_button = if self.processing {
            button("⏳ 解压中...").width(Length::Fill)
        } else if self.target_directory.is_none() {
            button("❌ 请先选择目标目录").width(Length::Fill)
        } else if !self.selected_files.is_empty() || self.source_directory.is_some() {
            button("✅ 开始解压").on_press(Message::StartExtraction).width(Length::Fill)
        } else {
            button("❌ 请先选择文件").width(Length::Fill)
        };

        // 左侧操作面板
        let left_panel = column![
            step1_title,
            file_buttons,
            text("").size(10),
            step2_title,
            directory_section,
            text("").size(10),
            step3_title,
            extract_button,
        ]
        .spacing(10)
        .padding(15)
        .width(Length::FillPortion(2));

        // ========== 右侧：文件列表和状态 ==========

        // 收集所有要解压的文件
        let mut all_files_to_extract = self.selected_files.clone();
        if let Some(source_dir) = &self.source_directory {
            all_files_to_extract.extend(scan_directory_for_archives(source_dir));
        }

        // 文件列表区域
        let files_section = if !all_files_to_extract.is_empty() {
            let mut files_column = Column::new().spacing(3);
            files_column = files_column.push(
                text(format!("📋 待解压文件 (共 {} 个)", all_files_to_extract.len()))
                    .size(16)
            );

            // 显示来源信息
            if !self.selected_files.is_empty() {
                files_column = files_column.push(
                    text(format!("   来源: 手动选择 {} 个", self.selected_files.len()))
                        .size(12)
                );
            }
            if let Some(source_dir) = &self.source_directory {
                let archive_count = scan_directory_for_archives(source_dir).len();
                files_column = files_column.push(
                    text(format!("   来源: 文件夹 {} ({} 个)",
                        source_dir.file_name().unwrap_or_default().to_string_lossy(),
                        archive_count))
                        .size(12)
                );
            }

            files_column = files_column.push(text("").size(5));

            // 文件列表（可滚动）
            let mut file_items = Column::new().spacing(2);
            for (index, file) in all_files_to_extract.iter().enumerate() {
                let file_name = file.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                file_items = file_items.push(
                    text(format!("{}. {}", index + 1, file_name))
                        .size(12)
                );
            }

            files_column = files_column.push(
                scrollable(file_items)
                    .height(Length::Fill)
            );

            files_column
        } else {
            let mut empty_column = Column::new();
            empty_column = empty_column.push(
                text("📋 待解压文件列表")
                    .size(16)
            );
            empty_column = empty_column.push(
                text("   暂无选择")
                    .size(12)
            );
            empty_column
        };

        // 进度和状态区域
        let progress_section = if self.processing && self.total_files > 0 {
            column![
                text("⏳ 解压进度").size(16),
                progress_bar(0.0..=1.0, self.progress),
                text(format!("{}/{} ({}%)",
                    self.current_file_index,
                    self.total_files,
                    (self.progress * 100.0) as u32
                ))
                .size(12),
            ]
            .spacing(5)
        } else if !self.status_message.is_empty() {
            column![
                text("ℹ️ 状态").size(16),
                text(&self.status_message).size(12),
            ]
            .spacing(5)
        } else {
            column![
                text("ℹ️ 状态").size(16),
                text("就绪").size(12),
            ]
            .spacing(5)
        };

        // 结果列表区域
        let results_section = if !self.results.is_empty() {
            let mut results_column = Column::new().spacing(3);

            let results_header = row![
                text(format!("📊 解压结果 ({} 个)", self.results.len())).size(16),
                button("🗑️ 清除").on_press(Message::ClearResults),
            ]
            .spacing(10)
            .align_items(Alignment::Center);

            results_column = results_column.push(results_header);
            results_column = results_column.push(text("").size(5));

            // 结果列表（可滚动）
            let mut result_items = Column::new().spacing(2);
            for result in &self.results {
                let status_icon = if result.success { "✅" } else { "❌" };
                let result_text = if result.success {
                    text(format!("{} {} - {}", status_icon, result.file_name, result.message))
                        .size(12)
                        .style(iced::Color::from_rgb(0.0, 0.7, 0.0))
                } else {
                    text(format!("{} {} - {}", status_icon, result.file_name, result.message))
                        .size(12)
                        .style(iced::Color::from_rgb(0.8, 0.0, 0.0))
                };
                result_items = result_items.push(result_text);
            }

            results_column = results_column.push(
                scrollable(result_items)
                    .height(Length::Fill)
            );

            results_column
        } else {
            let mut empty_column = Column::new();
            empty_column = empty_column.push(
                text("📊 解压结果")
                    .size(16)
            );
            empty_column = empty_column.push(
                text("   暂无结果")
                    .size(12)
            );
            empty_column
        };

        // 右侧面板（文件列表 + 进度 + 结果）
        let right_panel = column![
            files_section,
            text("").size(10),
            progress_section,
            text("").size(10),
            results_section,
        ]
        .spacing(10)
        .padding(15)
        .width(Length::FillPortion(3))
        .height(Length::Fill);

        // ========== 组装主界面 ==========
        let main_content = row![
            left_panel,
            right_panel,
        ]
        .spacing(15)
        .padding(15);

        let full_content = column![
            title,
            text("").size(5),
            main_content,
        ]
        .spacing(10)
        .padding(15);

        container(full_content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

// 扫描目录中的压缩文件
fn scan_directory_for_archives(dir: &PathBuf) -> Vec<PathBuf> {
    use walkdir::WalkDir;

    let mut archives = Vec::new();
    let extensions = ["zip", "tar", "gz", "bz2", "tgz", "tbz2"];

    for entry in WalkDir::new(dir)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Some(ext) = entry.path().extension() {
                if extensions.contains(&ext.to_str().unwrap_or("")) {
                    archives.push(entry.path().to_path_buf());
                }
            }
        }
    }

    archives
}

// 异步解压单个文件（用于流式进度更新）
async fn extract_single_file_async(
    file: PathBuf,
    target_dir: PathBuf,
    _current: usize,
    _total: usize,
) -> ExtractionResult {
    use tokio::task;

    let file_name = file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    // 在后台线程中执行解压
    let result = task::spawn_blocking(move || {
        match extract_single_file(&file, &target_dir) {
            Ok(msg) => Ok(msg),
            Err(e) => Err(e.to_string()),
        }
    })
    .await;

    match result {
        Ok(Ok(msg)) => ExtractionResult {
            file_name,
            success: true,
            message: msg,
        },
        Ok(Err(e)) => ExtractionResult {
            file_name,
            success: false,
            message: format!("错误: {}", e),
        },
        Err(e) => ExtractionResult {
            file_name,
            success: false,
            message: format!("任务错误: {}", e),
        },
    }
}

// 解压单个文件
fn extract_single_file(file: &PathBuf, target_dir: &PathBuf) -> Result<String, Box<dyn std::error::Error>> {
    let file_name = file.file_name()
        .ok_or("无效的文件名")?
        .to_string_lossy();

    // 创建与压缩包同名的目录
    let archive_name = get_archive_name(&file_name);
    let extract_dir = target_dir.join(&archive_name);
    std::fs::create_dir_all(&extract_dir)?;

    // 根据文件扩展名判断类型
    if file_name.ends_with(".zip") {
        extract_zip(file, &extract_dir)?;
        Ok(format!("ZIP 解压成功 -> {}", archive_name))
    } else if file_name.ends_with(".tar.gz") || file_name.ends_with(".tgz") {
        extract_tar_gz(file, &extract_dir)?;
        Ok(format!("TAR.GZ 解压成功 -> {}", archive_name))
    } else if file_name.ends_with(".tar.bz2") || file_name.ends_with(".tbz2") {
        extract_tar_bz2(file, &extract_dir)?;
        Ok(format!("TAR.BZ2 解压成功 -> {}", archive_name))
    } else if file_name.ends_with(".tar") {
        extract_tar(file, &extract_dir)?;
        Ok(format!("TAR 解压成功 -> {}", archive_name))
    } else if file_name.ends_with(".gz") {
        extract_gz(file, &extract_dir)?;
        Ok(format!("GZ 解压成功 -> {}", archive_name))
    } else if file_name.ends_with(".bz2") {
        extract_bz2(file, &extract_dir)?;
        Ok(format!("BZ2 解压成功 -> {}", archive_name))
    } else {
        Err("不支持的文件格式".into())
    }
}

// 获取压缩包的基础名称（去除扩展名）
fn get_archive_name(file_name: &str) -> String {
    if file_name.ends_with(".tar.gz") {
        file_name.trim_end_matches(".tar.gz").to_string()
    } else if file_name.ends_with(".tar.bz2") {
        file_name.trim_end_matches(".tar.bz2").to_string()
    } else if file_name.ends_with(".tgz") {
        file_name.trim_end_matches(".tgz").to_string()
    } else if file_name.ends_with(".tbz2") {
        file_name.trim_end_matches(".tbz2").to_string()
    } else if file_name.ends_with(".zip") {
        file_name.trim_end_matches(".zip").to_string()
    } else if file_name.ends_with(".tar") {
        file_name.trim_end_matches(".tar").to_string()
    } else if file_name.ends_with(".gz") {
        file_name.trim_end_matches(".gz").to_string()
    } else if file_name.ends_with(".bz2") {
        file_name.trim_end_matches(".bz2").to_string()
    } else {
        file_name.to_string()
    }
}

// 解压 ZIP 文件
fn extract_zip(file: &PathBuf, target_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use zip::ZipArchive;

    let file_handle = File::open(file)?;
    let mut archive = ZipArchive::new(file_handle)?;

    for i in 0..archive.len() {
        let mut file_in_zip = archive.by_index(i)?;
        let outpath = match file_in_zip.enclosed_name() {
            Some(path) => target_dir.join(path),
            None => continue,
        };

        if file_in_zip.name().ends_with('/') {
            std::fs::create_dir_all(&outpath)?;
        } else {
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    std::fs::create_dir_all(p)?;
                }
            }
            let mut outfile = File::create(&outpath)?;
            std::io::copy(&mut file_in_zip, &mut outfile)?;
        }

        // 设置权限 (Unix)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Some(mode) = file_in_zip.unix_mode() {
                std::fs::set_permissions(&outpath, std::fs::Permissions::from_mode(mode))?;
            }
        }
    }

    Ok(())
}

// 解压 TAR 文件
fn extract_tar(file: &PathBuf, target_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use tar::Archive;

    let file_handle = File::open(file)?;
    let mut archive = Archive::new(file_handle);
    archive.unpack(target_dir)?;

    Ok(())
}

// 解压 TAR.GZ 文件
fn extract_tar_gz(file: &PathBuf, target_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use flate2::read::GzDecoder;
    use tar::Archive;

    let file_handle = File::open(file)?;
    let decoder = GzDecoder::new(file_handle);
    let mut archive = Archive::new(decoder);
    archive.unpack(target_dir)?;

    Ok(())
}

// 解压 TAR.BZ2 文件
fn extract_tar_bz2(file: &PathBuf, target_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use bzip2::read::BzDecoder;
    use tar::Archive;

    let file_handle = File::open(file)?;
    let decoder = BzDecoder::new(file_handle);
    let mut archive = Archive::new(decoder);
    archive.unpack(target_dir)?;

    Ok(())
}

// 解压 GZ 文件
fn extract_gz(file: &PathBuf, target_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use flate2::read::GzDecoder;

    let file_handle = File::open(file)?;
    let mut decoder = GzDecoder::new(file_handle);

    // 获取输出文件名（去掉 .gz 扩展名）
    let file_stem = file.file_stem()
        .ok_or("无效的文件名")?;
    let output_path = target_dir.join(file_stem);

    let mut output_file = File::create(output_path)?;
    std::io::copy(&mut decoder, &mut output_file)?;

    Ok(())
}

// 解压 BZ2 文件
fn extract_bz2(file: &PathBuf, target_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use bzip2::read::BzDecoder;

    let file_handle = File::open(file)?;
    let mut decoder = BzDecoder::new(file_handle);

    // 获取输出文件名（去掉 .bz2 扩展名）
    let file_stem = file.file_stem()
        .ok_or("无效的文件名")?;
    let output_path = target_dir.join(file_stem);

    let mut output_file = File::create(output_path)?;
    std::io::copy(&mut decoder, &mut output_file)?;

    Ok(())
}
