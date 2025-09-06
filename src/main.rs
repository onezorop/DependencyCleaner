mod types;
mod scanner;
mod ui;
mod task;
mod logging;
mod app;
mod i18n;

use eframe::egui;
use app::DependencyCleanerApp;

fn main() -> Result<(), eframe::Error> {
    // 设置环境变量以启用更好的错误报告
    // env_logger::init(); // 我们使用自己的日志系统

    // 根据平台使用不同的 eframe API
    #[cfg(windows)]
    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(900.0, 650.0)),
        min_window_size: Some(egui::vec2(800.0, 600.0)),
        icon_data: None, // Windows 下使用 eframe 0.23 API
        ..Default::default()
    };

    #[cfg(not(windows))]
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_min_inner_size([800.0, 600.0])
            .with_icon(
                // macOS/Linux 下使用 eframe 0.28 API
                eframe::icon_data::from_png_bytes(&[]).unwrap_or_default(),
            ),
        ..Default::default()
    };

    // 根据平台使用不同的回调类型
    #[cfg(windows)]
    let app_creator: Box<dyn FnOnce(&eframe::CreationContext<'_>) -> Box<dyn eframe::App>> = Box::new(|cc| {
        // 配置中文字体
        setup_custom_fonts(&cc.egui_ctx);
        Box::new(DependencyCleanerApp::new(cc)) // eframe 0.23 不需要 Result 包装
    });

    #[cfg(not(windows))]
    let app_creator: Box<dyn FnOnce(&eframe::CreationContext<'_>) -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>>> = Box::new(|cc| {
        // 配置中文字体
        setup_custom_fonts(&cc.egui_ctx);
        Ok(Box::new(DependencyCleanerApp::new(cc))) // eframe 0.28 需要 Result 包装
    });

    eframe::run_native(
        "Dependency Cleaner", // 窗口标题默认使用英文，应用内部会根据语言设置动态显示
        options,
        app_creator,
    )
}

/// 设置支持中文的自定义字体
fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    
    let mut font_loaded = false;
    
    // 先尝试可能存在的系统字体
    #[cfg(target_os = "macos")]
    {
        let font_paths = [
            "/System/Library/Fonts/Hiragino Sans GB.ttc",  // 冬青黑体中文
            "/System/Library/Fonts/STHeiti Medium.ttc",     // 华文黑体
            "/System/Library/Fonts/STHeiti Light.ttc",     // 华文黑体轻
            "/System/Library/Fonts/Helvetica.ttc",         // 系统默认
        ];
        
        for (i, font_path) in font_paths.iter().enumerate() {
            match std::fs::read(font_path) {
                Ok(font_data) => {
                    let font_name = match i {
                        0 => "HiraginoSansGB",
                        1 => "STHeitiMedium", 
                        2 => "STHeitiLight",
                        3 => "Helvetica",
                        _ => "System",
                    };
                    
                    fonts.font_data.insert(
                        font_name.to_owned(),
                        egui::FontData::from_owned(font_data),
                    );
                    
                    // 设置为主要字体
                    fonts.families.get_mut(&egui::FontFamily::Proportional)
                        .unwrap()
                        .insert(0, font_name.to_owned());
                        
                    fonts.families.get_mut(&egui::FontFamily::Monospace)
                        .unwrap()
                        .insert(0, font_name.to_owned());
                        
                    tracing::info!("成功加载字体: {} ({})", font_name, font_path);
                    font_loaded = true;
                    break;
                }
                Err(_) => {
                    tracing::debug!("字体文件不存在或无法读取: {}", font_path);
                }
            }
        }
    }
    
    // Windows 系统字体
    #[cfg(target_os = "windows")]
    {
        let font_paths = [
            "C:\\Windows\\Fonts\\msyh.ttc",      // 微软雅黑
            "C:\\Windows\\Fonts\\simhei.ttf",    // 黑体
            "C:\\Windows\\Fonts\\simsun.ttc",    // 宋体
        ];
        
        for (i, font_path) in font_paths.iter().enumerate() {
            if let Ok(font_data) = std::fs::read(font_path) {
                let font_name = match i {
                    0 => "Microsoft YaHei",
                    1 => "SimHei",
                    2 => "SimSun",
                    _ => "System",
                };
                
                fonts.font_data.insert(
                    font_name.to_owned(),
                    egui::FontData::from_owned(font_data),
                );
                
                fonts.families.get_mut(&egui::FontFamily::Proportional)
                    .unwrap()
                    .insert(0, font_name.to_owned());
                    
                fonts.families.get_mut(&egui::FontFamily::Monospace)
                    .unwrap()
                    .insert(0, font_name.to_owned());
                    
                font_loaded = true;
                break;
            }
        }
    }
    
    // Linux 系统字体
    #[cfg(target_os = "linux")]
    {
        // 尝试常见的中文字体路径
        let font_paths = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/adobe-source-han-sans/SourceHanSansCN-Regular.otf",
        ];
        
        for font_path in &font_paths {
            if let Ok(font_data) = std::fs::read(font_path) {
                fonts.font_data.insert(
                    "System".to_owned(),
                    egui::FontData::from_owned(font_data),
                );
                
                fonts.families.get_mut(&egui::FontFamily::Proportional)
                    .unwrap()
                    .insert(0, "System".to_owned());
                    
                font_loaded = true;
                break;
            }
        }
    }
    
    // 如果没有加载系统字体，强化egui内置字体的Unicode支持
    if !font_loaded {
        tracing::warn!("未加载系统字体，强化内置字体Unicode支持");
        
        // 确保所有可用的内置字体都被包含进来
        let builtin_fonts = vec![
            "emoji-icon-font.ttf".to_string(),
            "NotoEmoji-Regular.ttf".to_string(),
            "Ubuntu-Light.ttf".to_string(),
            "ProggyClean.ttf".to_string(),
        ];
        
        // 为比例字体添加支持
        if let Some(proportional_fonts) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            for font in &builtin_fonts {
                if !proportional_fonts.contains(font) {
                    proportional_fonts.push(font.clone());
                }
            }
        }
        
        // 为等宽字体添加支持
        if let Some(monospace_fonts) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            for font in &builtin_fonts {
                if !monospace_fonts.contains(font) {
                    monospace_fonts.push(font.clone());
                }
            }
        }
        
        // 设置更好的默认字体大小和间距，以更好地显示中文字符
        // 这可以帮助减少方框乱码的问题
        tracing::info!("配置字体大小和间距以支持中文字符");
    }
    
    // 应用字体设置
    ctx.set_fonts(fonts);
    
    // 进一步调整字体显示设置
    let mut style = (*ctx.style()).clone();
    // 设置默认字体大小为14像素，更适合中文显示
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(18.0, egui::FontFamily::Proportional),
    );
    ctx.set_style(style);
    
    tracing::info!("字体配置完成，加载状态: {}", if font_loaded { "系统字体" } else { "内置字体+优化" });
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_main_function_compiles() {
        // 这个测试只是确保main函数能够编译
        // 实际的GUI测试需要更复杂的设置
        assert!(true);
    }
}