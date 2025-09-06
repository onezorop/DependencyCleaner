use egui::{Context, Ui, RichText, Color32};
use crate::types::{AppState, ScanStatus, DeleteStatus, format_bytes};
use crate::i18n::{I18n, Language};

/// 主界面视图
pub fn render_main_view(ctx: &Context, app_state: &mut AppState) -> MainViewActions {
    let mut actions = MainViewActions::default();

    // 移除调试版本语言选择器
    
    egui::CentralPanel::default().show(ctx, |ui| {
        // 目录选择和扫描控制区域（合并为一行）
        render_directory_and_scan_controls(ui, app_state, &mut actions);
        
        ui.separator();

        // 扫描类型选择区域（隐藏）
        // render_scan_type_selection(ui, app_state, &mut actions);
        // ui.separator();

        // 计算可用高度，预留状态栏和按钮行空间
        let status_bar_height = 25.0; // 状态栏高度
        let separator_height = 2.0; // 分隔线高度
        let button_row_height = 50.0; // 按钮行高度（增加了上下空白）
        let available_height = ui.available_height() - status_bar_height - separator_height - button_row_height;
        
        // 扫描结果表格 - 使用计算出的可用高度
        ui.allocate_ui(egui::vec2(ui.available_width(), available_height.max(100.0)), |ui| {
            render_results_table(ui, app_state, &mut actions);
        });
        
        // 分隔线 - 在功能按钮上方
        let window_rect = ui.ctx().screen_rect();
        let separator_y = window_rect.max.y - status_bar_height - button_row_height;
        ui.allocate_ui_at_rect(
            egui::Rect::from_min_size(
                egui::pos2(0.0, separator_y),
                egui::vec2(ui.available_width(), separator_height)
            ),
            |ui| {
                ui.separator();
            }
        );
        
        // 底部控制区域 - 固定在状态栏上方，分隔线下方
        let button_y = separator_y + separator_height;
        ui.allocate_ui_at_rect(
            egui::Rect::from_min_size(
                egui::pos2(0.0, button_y),
                egui::vec2(ui.available_width(), button_row_height)
            ),
            |ui| {
                // 上下居中布局，保持一致的空白空间
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), button_row_height),
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        render_bottom_controls(ui, app_state, &mut actions);
                    }
                );
            }
        );
    });

    actions
}

/// 主界面操作结果
#[derive(Debug, Default)]
pub struct MainViewActions {
    pub select_directory: bool,
    pub start_scan: bool,
    pub cancel_scan: bool,
    pub delete_selected: bool,
    pub select_all: bool,
    pub clear_selection: bool,
    pub toggle_verbose_logging: bool,
    pub type_toggles: std::collections::HashMap<String, bool>,
    pub item_selections: std::collections::HashMap<String, bool>,
    // 集成的菜单功能
    pub quit: bool,
    pub show_logs: bool,
    pub show_settings: bool,
    pub show_about: bool,
    pub change_language: Option<Language>,
}

/// 渲染目录选择和扫描控制区域（合并为一行）
fn render_directory_and_scan_controls(ui: &mut Ui, app_state: &AppState, actions: &mut MainViewActions) {
    let i18n = &app_state.i18n;
    
    ui.horizontal(|ui| {
        // 目录选择按钮 - 扫描时禁用
        let select_enabled = !matches!(app_state.scan_status, ScanStatus::Scanning { .. });
        
        let select_button_color = if select_enabled {
            egui::Color32::from_rgb(248, 249, 250) // 启用时浅灰色背景
        } else {
            egui::Color32::from_rgb(233, 236, 239) // 禁用时更浅的灰色
        };
        
        let select_button = egui::Button::new(format!("📁 {}", i18n.t("select_directory")))
            .fill(select_button_color)
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(206, 212, 218)))
            .rounding(egui::Rounding::same(4.0));
        
        ui.add_enabled_ui(select_enabled, |ui| {
            let button_response = ui.add_sized([150.0, 28.0], select_button);
            if button_response.clicked() {
                actions.select_directory = true;
            }
        });
        
        ui.add_space(8.0);
        
        // 计算路径显示区域的可用宽度（总宽度减去按钮和间距）
        let total_width = ui.available_width();
        let buttons_width = 70.0 + 6.0 + 70.0; // 扫描按钮 + 间距 + 取消按钮
        let path_width = total_width - buttons_width - 10.0; // 减去右侧间距
        // 路径显示在选择按钮后面，使用计算出的可用空间
        if let Some(ref root_dir) = app_state.root_directory {
            let path_str = root_dir.display().to_string();
            
            // 智能路径显示处理 - 根据实际可用宽度
            let display_path = if path_width > 100.0 {
                // 计算字符宽度（使用平均字符宽度估算）
                let avg_char_width = ui.fonts(|f| {
                    f.glyph_width(&egui::TextStyle::Body.resolve(ui.style()), 'W') // 使用较宽字符估算
                });
                let max_chars = (path_width / avg_char_width).floor() as usize;
                
                if path_str.chars().count() as f32 * avg_char_width > path_width {
                    // 路径太长需要截断
                    if max_chars > 25 {
                        // 智能截断：保留前部分和后部分
                        let front_chars = max_chars / 3;
                        let back_chars = max_chars - front_chars - 3; // 减去"..."
                        
                        // 跨平台路径分隔符处理
                        #[cfg(windows)]
                        let path_separator = "\\";
                        #[cfg(not(windows))]
                        let path_separator = "/";
                        
                        // 在路径分隔符处截断
                        let front_part = if let Some(pos) = path_str[..front_chars.min(path_str.len())]
                            .rfind(path_separator) {
                            &path_str[..pos]
                        } else {
                            &path_str[..front_chars.min(path_str.len())]
                        };
                        
                        let back_part = if back_chars < path_str.len() {
                            if let Some(pos) = path_str[path_str.len() - back_chars..]
                                .find(path_separator) {
                                &path_str[path_str.len() - back_chars + pos..]
                            } else {
                                &path_str[path_str.len() - back_chars..]
                            }
                        } else {
                            &path_str
                        };
                        
                        format!("{}{}{}", front_part, "...", back_part)
                    } else {
                        // 路径太短，只显示末尾
                        format!("...{}", &path_str[path_str.len().saturating_sub(max_chars - 3)..])
                    }
                } else {
                    path_str
                }
            } else {
                // 可用宽度太小，只显示文件名
                root_dir.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            };
            
            // 路径显示框架 - 简洁样式
            ui.allocate_ui(egui::vec2(path_width.max(50.0), 28.0), |ui| {
                let path_frame = egui::Frame::none()
                    .fill(egui::Color32::from_rgb(250, 251, 252)) // 更浅的背景
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(220, 223, 228))) // 更柔和的边框
                    .rounding(egui::Rounding::same(3.0))
                    .inner_margin(egui::Margin::symmetric(6.0, 3.0));
                
                path_frame.show(ui, |ui| {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let label_response = ui.label(
                            egui::RichText::new(display_path)
                                .color(egui::Color32::from_rgb(52, 58, 64)) // 深一点的文字颜色
                                .size(12.0)
                                .family(egui::FontFamily::Monospace) // 使用等宽字体显示路径
                        );
                        
                        // 悬停显示完整路径
                        label_response.on_hover_text(i18n.tf("full_path", &[&root_dir.display().to_string()]));
                    });
                });
            });
        } else {
            // 未选择目录时显示提示
            ui.allocate_ui(egui::vec2(path_width.max(50.0), 28.0), |ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(i18n.t("please_select_directory"))
                            .color(egui::Color32::from_rgb(134, 142, 150))
                            .size(12.0)
                            .italics()
                    );
                });
            });
        }
        
        // 右侧按钮 - 使用剩余宽度中的固定部分，确保始终在右侧
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // 取消按钮 - 最右侧
            let cancel_enabled = matches!(app_state.scan_status, ScanStatus::Scanning { .. });
            
            let cancel_button_color = if cancel_enabled {
                egui::Color32::from_rgb(248, 249, 250) // 启用时浅灰色
            } else {
                egui::Color32::from_rgb(233, 236, 239) // 禁用时更浅
            };
            
            let cancel_button = egui::Button::new(i18n.t("cancel"))
                .fill(cancel_button_color)
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(206, 212, 218)))
                .rounding(egui::Rounding::same(4.0));
            
            if ui.add_sized([70.0, 28.0], cancel_button).clicked() && cancel_enabled {
                actions.cancel_scan = true;
            }

            ui.add_space(6.0);

            // 扫描按钮 - 右侧第二个
            let scan_enabled = app_state.root_directory.is_some() 
                && !matches!(app_state.scan_status, ScanStatus::Scanning { .. });
            
            let scan_button_color = if scan_enabled {
                egui::Color32::from_rgb(248, 249, 250) // 启用时浅灰色
            } else {
                egui::Color32::from_rgb(233, 236, 239) // 禁用时更浅
            };
            
            let scan_button = egui::Button::new(i18n.t("scan"))
                .fill(scan_button_color)
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(206, 212, 218)))
                .rounding(egui::Rounding::same(4.0));
            
            ui.add_enabled_ui(scan_enabled, |ui| {
                if ui.add_sized([70.0, 28.0], scan_button).clicked() {
                    actions.start_scan = true;
                }
            });
        });
    });
}

/// 渲染扫描类型选择区域（一行布局，固定位置）
#[allow(dead_code)] // 暂时隐藏此功能
fn render_scan_type_selection(ui: &mut Ui, app_state: &AppState, actions: &mut MainViewActions) {
    let i18n = &app_state.i18n;
    
    ui.horizontal(|ui| {
        ui.label(i18n.t("scan_types"));
        
        // 使用固定布局确保选择框位置不会因为文本长度变化而移动
        for (type_name, enabled) in &app_state.supported_types {
            let display_name = match type_name.as_str() {
                "node_modules" => "node_modules",
                "build" => "build", 
                "target" => "target",
                _ => type_name,
            };

            let mut current_enabled = *enabled;
            // 固定选择框位置，使用allocate_ui确保布局一致
            ui.allocate_ui(egui::vec2(20.0, ui.spacing().interact_size.y), |ui| {
                if ui.checkbox(&mut current_enabled, "").changed() {
                    actions.type_toggles.insert(type_name.clone(), current_enabled);
                }
            });
            ui.label(display_name);
            
            ui.add_space(10.0); // 选项之间的间距
        }
    });
}

/// 渲染结果表格
fn render_results_table(ui: &mut Ui, app_state: &AppState, actions: &mut MainViewActions) {
    let i18n = &app_state.i18n;
    
    if app_state.scan_results.is_empty() {
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), ui.available_height()),
            egui::Layout::centered_and_justified(egui::Direction::TopDown),
            |ui| {
                ui.label(egui::RichText::new(i18n.t("no_scan_results"))
                    .size(16.0)
                    .color(egui::Color32::GRAY));
            }
        );
        return;
    }

    // 表格头部和内容 - 使用全部可用高度
    egui::ScrollArea::vertical()
        .max_height(ui.available_height())
        .auto_shrink([false, true])
        .show(ui, |ui| {
            // 动态计算列宽度 - 更精确的宽度分配
            let available_width = ui.available_width() - 20.0; // 减去滚动条宽度
            let checkbox_width = 35.0;
            let type_width = 110.0;
            let size_width = 120.0;
            let count_width = 100.0;
            let path_width = available_width - checkbox_width - type_width - size_width - count_width - 40.0; // 减去间距
            
            egui::Grid::new("results_table")
                .num_columns(5)
                .striped(true)
                .min_col_width(0.0)
                .max_col_width(f32::INFINITY)
                .spacing([20.0, 4.0]) // 20px 水平间距，4px 垂直间距
                .show(ui, |ui| {
                    // 表头
                    ui.allocate_ui(egui::vec2(checkbox_width, ui.spacing().interact_size.y), |ui| {
                        ui.label(""); // 复选框列
                    });
                    ui.allocate_ui(egui::vec2(path_width.max(100.0), ui.spacing().interact_size.y), |ui| {
                        ui.label(RichText::new(i18n.t("path")).strong());
                    });
                    ui.allocate_ui(egui::vec2(type_width, ui.spacing().interact_size.y), |ui| {
                        ui.label(RichText::new(i18n.t("type")).strong());
                    });
                    ui.allocate_ui(egui::vec2(size_width, ui.spacing().interact_size.y), |ui| {
                        ui.label(RichText::new(i18n.t("size")).strong());
                    });
                    ui.allocate_ui(egui::vec2(count_width, ui.spacing().interact_size.y), |ui| {
                        ui.label(RichText::new(i18n.t("file_count")).strong());
                    });
                    ui.end_row();

                    // 数据行
                    for result in &app_state.scan_results {
                        let mut selected = app_state.selected_items.contains(&result.id);
                        
                        // 复选框列
                        ui.allocate_ui(egui::vec2(checkbox_width, ui.spacing().interact_size.y), |ui| {
                            if ui.checkbox(&mut selected, "").changed() {
                                actions.item_selections.insert(result.id.clone(), selected);
                            }
                        });

                        // 路径显示列 - 自适应宽度
                        ui.allocate_ui(egui::vec2(path_width.max(100.0), ui.spacing().interact_size.y), |ui| {
                            let full_path = format!("{}/{}", 
                                result.parent_name(),
                                result.path.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                            );
                            
                            // 智能路径截断
                            let display_path = if path_width > 50.0 {
                                let avg_char_width = ui.fonts(|f| {
                                    f.glyph_width(&egui::TextStyle::Body.resolve(ui.style()), 'A')
                                });
                                let max_chars = (path_width / avg_char_width).floor() as usize;
                                
                                if full_path.len() > max_chars && max_chars > 10 {
                                    // 智能截断：保留最重要的部分
                                    let cache_dir = result.path.file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy();
                                    
                                    let parent_part = result.parent_name();
                                    let available_for_parent = max_chars.saturating_sub(cache_dir.len() + 4); // 减去 "/..." 和 缓存目录名
                                    
                                    if available_for_parent > 5 {
                                        format!("{}/.../{}" ,
                                            &parent_part[..available_for_parent.min(parent_part.len())],
                                            cache_dir
                                        )
                                    } else {
                                        format!(".../{}", cache_dir)
                                    }
                                } else {
                                    full_path
                                }
                            } else {
                                // 宽度太小，只显示缓存目录名
                                result.path.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string()
                            };
                            
                            ui.label(display_path)
                                .on_hover_text(i18n.tf("full_path", &[&result.path.display().to_string()]));
                        });
                        
                        // 类型列
                        ui.allocate_ui(egui::vec2(type_width, ui.spacing().interact_size.y), |ui| {
                            ui.label(&result.cache_type);
                        });
                        
                        // 大小列
                        ui.allocate_ui(egui::vec2(size_width, ui.spacing().interact_size.y), |ui| {
                            ui.label(result.format_size());
                        });
                        
                        // 文件数列
                        ui.allocate_ui(egui::vec2(count_width, ui.spacing().interact_size.y), |ui| {
                            ui.label(result.file_count.to_string());
                        });
                        
                        ui.end_row();
                    }
                });
        });
}

/// 渲染底部控制区域
fn render_bottom_controls(ui: &mut Ui, app_state: &AppState, actions: &mut MainViewActions) {
    let i18n = &app_state.i18n;
    
    ui.horizontal(|ui| {
        // 在功能按钮前空出20px
        ui.add_space(20.0);
        
        // 删除选中项按钮 - 根据选中内容设置是否可点击
        let delete_enabled = !app_state.selected_items.is_empty() 
            && matches!(app_state.delete_status, DeleteStatus::Idle)
            && !app_state.scan_results.is_empty();
        
        let delete_button = egui::Button::new(format!("🗑️ {}", i18n.t("delete_selected")))
            .fill(if delete_enabled {
                egui::Color32::from_rgb(220, 53, 69) // 红色表示删除
            } else {
                egui::Color32::from_rgb(233, 236, 239) // 禁用时灰色
            })
            .rounding(egui::Rounding::same(6.0));
            
        ui.add_enabled_ui(delete_enabled, |ui| {
            if ui.add_sized([140.0, 30.0], delete_button).clicked() {
                actions.delete_selected = true;
            }
        });

        ui.add_space(12.0);

        // 全选按钮 - 根据扫描结果设置是否可点击
        let select_all_enabled = !app_state.scan_results.is_empty()
            && app_state.selected_items.len() < app_state.scan_results.len();
            
        let select_all_button = egui::Button::new(format!("✅ {}", i18n.t("select_all")))
            .fill(if select_all_enabled {
                egui::Color32::from_rgb(40, 167, 69) // 绿色表示选择
            } else {
                egui::Color32::from_rgb(233, 236, 239) // 禁用时灰色
            })
            .rounding(egui::Rounding::same(6.0));
        
        ui.add_enabled_ui(select_all_enabled, |ui| {
            if ui.add_sized([90.0, 30.0], select_all_button).clicked() {
                actions.select_all = true;
            }
        });

        ui.add_space(8.0);
        
        // 清除选择按钮 - 根据是否有选中内容设置是否可点击
        let clear_enabled = !app_state.selected_items.is_empty();
        
        let clear_button = egui::Button::new(format!("❌ {}", i18n.t("clear_selection")))
            .fill(if clear_enabled {
                egui::Color32::from_rgb(255, 193, 7) // 黄色表示清除
            } else {
                egui::Color32::from_rgb(233, 236, 239) // 禁用时灰色
            })
            .rounding(egui::Rounding::same(6.0));
        
        ui.add_enabled_ui(clear_enabled, |ui| {
            if ui.add_sized([70.0, 30.0], clear_button).clicked() {
                actions.clear_selection = true;
            }
        });

        ui.add_space(15.0);

        // 详细日志开关
        let mut verbose = app_state.enable_verbose_logging;
        ui.allocate_ui(egui::vec2(18.0, 30.0), |ui| {
            ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                if ui.checkbox(&mut verbose, "").changed() {
                    actions.toggle_verbose_logging = true;
                }
            });
        });
        ui.label(egui::RichText::new(i18n.t("enable_verbose_logging")).size(13.0));
        
        ui.add_space(15.0);
        
        // 工具功能按钮 - 使用纯文本按钮，去掉方框
        let log_button = egui::Button::new(i18n.t("logs"))
            .fill(egui::Color32::TRANSPARENT)
            .rounding(egui::Rounding::same(4.0));
        
        if ui.add_sized([50.0, 30.0], log_button).clicked() {
            actions.show_logs = true;
        }
        
        ui.add_space(8.0);
        
        let settings_button = egui::Button::new(i18n.t("settings"))
            .fill(egui::Color32::TRANSPARENT)
            .rounding(egui::Rounding::same(4.0));
        
        if ui.add_sized([60.0, 30.0], settings_button).clicked() {
            actions.show_settings = true;
        }
        
        // 不再显示退出按钮和关于按钮
    });
}

/// 渲染确认删除对话框
pub fn render_delete_confirmation_dialog(
    ctx: &Context,
    open: &mut bool,
    selected_count: usize,
    total_size: u64,
    i18n: &I18n,
) -> bool {
    let mut confirmed = false;
    let mut should_close = false;

    egui::Window::new(i18n.t("confirm_delete"))
        .open(open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .default_size([320.0, 140.0])  // 设置固定的紧凑尺寸
        .show(ctx, |ui| {
            // 消息文本
            ui.vertical_centered(|ui| {
                ui.label(i18n.tf("confirm_delete_message", &[
                    &selected_count.to_string(),
                    &format_bytes(total_size)
                ]));
            });

            ui.add_space(10.0);  // 减少间距

            // 水平居中显示确认和取消按钮
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 40.0),
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    ui.horizontal_centered(|ui| {
                        // 使用稍微大一些的按钮以便于点击
                        if ui.add_sized([80.0, 32.0], egui::Button::new(i18n.t("confirm"))).clicked() {
                            confirmed = true;
                            should_close = true;
                        }

                        ui.add_space(15.0);  // 按钮间距

                        if ui.add_sized([80.0, 32.0], egui::Button::new(i18n.t("cancel_action"))).clicked() {
                            should_close = true;
                        }
                    });
                },
            );
        });

    if should_close {
        *open = false;
    }

    confirmed
}

/// 渲染日志查看器窗口
pub fn render_log_viewer(ctx: &Context, open: &mut bool, log_entries: &[crate::logging::LogEntry], i18n: &I18n) {
    egui::Window::new(i18n.t("log_viewer"))
        .open(open)
        .default_size([600.0, 400.0])
        .resizable(true)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(i18n.tf("log_entries", &[&log_entries.len().to_string()]));
            });

            ui.separator();

            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for entry in log_entries {
                        let color = match entry.level {
                            crate::logging::LogLevel::Error => Color32::RED,
                            crate::logging::LogLevel::Warn => Color32::YELLOW,
                            crate::logging::LogLevel::Info => Color32::WHITE,
                            crate::logging::LogLevel::Debug => Color32::LIGHT_BLUE,
                            crate::logging::LogLevel::Trace => Color32::GRAY,
                        };

                        ui.colored_label(color, entry.format_full());
                    }
                });
        });
}

/// 渲染关于窗口
pub fn render_about_window(ctx: &Context, open: &mut bool, i18n: &I18n) {
    egui::Window::new(i18n.t("about"))
        .open(open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.heading(i18n.t("app_title"));
            ui.label(i18n.t("about_version"));
            ui.separator();
            
            ui.label(i18n.t("about_description"));
            ui.separator();
            
            ui.label(i18n.t("about_supported_types"));
            ui.label(i18n.t("about_nodejs"));
            ui.label(i18n.t("about_cmake"));
            ui.label(i18n.t("about_rust"));
            ui.separator();
            
            ui.label(i18n.t("about_tech_stack"));
            ui.label(i18n.t("about_rust_gui"));
            ui.label(i18n.t("about_rayon"));
            ui.label(i18n.t("about_walkdir"));
            ui.label(i18n.t("about_tracing"));
        });
}

/// 渲染设置窗口
pub fn render_settings_window(ctx: &Context, open: &mut bool, app_state: &mut AppState) -> SettingsActions {
    let mut actions = SettingsActions::default();
    let i18n = &app_state.i18n;

    egui::Window::new(i18n.t("settings"))
        .open(open)
        .default_size([400.0, 300.0])
        .resizable(true)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.heading(i18n.t("scan_settings"));
            ui.separator();

            // 扫描深度设置
            ui.horizontal(|ui| {
                ui.label(i18n.t("max_scan_depth"));
                // 这里可以添加深度设置控件
                ui.label("10 (fixed)");
            });

            // 线程数设置
            ui.horizontal(|ui| {
                ui.label(i18n.t("thread_count"));
                ui.label(i18n.t("auto"));
            });

            ui.separator();

            // 语言设置
            ui.heading(i18n.t("language_settings"));
            ui.separator();
            
            ui.horizontal(|ui| {
                ui.label(i18n.t("language"));
                
                let current_lang = app_state.i18n.current_language();
                egui::ComboBox::from_label("")
                    .selected_text(current_lang.display_name())
                    .show_ui(ui, |ui| {
                        for &lang in Language::all() {
                            if ui.selectable_value(&mut actions.selected_language, Some(lang), lang.display_name()).clicked() {
                                // 语言选择改变会在SettingsActions中处理
                            }
                        }
                    });
            });
            
            ui.separator();

            ui.heading(i18n.t("log_settings"));
            ui.separator();

            // 日志级别设置
            ui.horizontal(|ui| {
                ui.label(i18n.t("log_level"));
                if ui.button("INFO").clicked() {
                    actions.set_log_level = Some(crate::logging::LogLevel::Info);
                }
                if ui.button("DEBUG").clicked() {
                    actions.set_log_level = Some(crate::logging::LogLevel::Debug);
                }
            });

            // 详细日志
            let mut verbose = app_state.enable_verbose_logging;
            if ui.checkbox(&mut verbose, i18n.t("enable_verbose_logging")).changed() {
                actions.toggle_verbose = true;
            }

            ui.separator();

            ui.heading(i18n.t("cache_cleanup"));
            ui.separator();

            if ui.button(i18n.t("clear_app_logs")).clicked() {
                actions.clear_logs = true;
            }
        });

    actions
}

/// 设置窗口操作结果
#[derive(Debug, Default)]
pub struct SettingsActions {
    pub set_log_level: Option<crate::logging::LogLevel>,
    pub toggle_verbose: bool,
    pub clear_logs: bool,
    pub selected_language: Option<Language>,
}

// 菜单栏功能已移除 - 所有功能现在集成到主界面中

// 菜单栏操作结果 - 已移除，功能集成到主界面

/// 渲染状态栏
pub fn render_status_bar(ctx: &Context, app_state: &AppState) {
    let i18n = &app_state.i18n;
    
    egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            // 扫描状态显示（带颜色）
            let status_text = app_state.scan_status.display_text(i18n);
            let status_color = match app_state.scan_status {
                ScanStatus::Idle => Color32::GRAY,
                ScanStatus::Scanning { .. } => Color32::BLUE,
                ScanStatus::Completed { .. } => Color32::GREEN,
                ScanStatus::Error(_) => Color32::RED,
            };
            ui.colored_label(status_color, format!("{}: {}", i18n.t("scan"), status_text));

            // 删除状态显示（带颜色）
            if !matches!(app_state.delete_status, DeleteStatus::Idle) {
                ui.separator();
                let delete_text = app_state.delete_status.display_text(i18n);
                let delete_color = match app_state.delete_status {
                    DeleteStatus::Idle => Color32::GRAY,
                    DeleteStatus::Deleting { .. } => Color32::YELLOW,
                    DeleteStatus::Completed { .. } => Color32::GREEN,
                    DeleteStatus::Error(_) => Color32::RED,
                };
                ui.colored_label(delete_color, format!("{}: {}", i18n.t("delete_selected"), delete_text));
            }

            ui.separator();

            // 统计信息
            if !app_state.scan_results.is_empty() {
                let (count, size) = app_state.total_stats();
                ui.label(i18n.tf("total_stats", &[&count.to_string(), &format_bytes(size)]));
                
                // 选中项统计
                if !app_state.selected_items.is_empty() {
                    ui.separator();
                    ui.label(i18n.tf("selected_stats", &[
                        &app_state.selected_count().to_string(),
                        &format_bytes(app_state.selected_total_size())
                    ]));
                }
            }

            // 右对齐显示就绪状态
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(i18n.t("ready"));
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ScanResult;
    use std::path::PathBuf;

    #[allow(dead_code)]
    fn create_test_app_state() -> AppState {
        let mut state = AppState::default();
        
        // 添加测试数据
        let result = ScanResult {
            path: PathBuf::from("/test/project/node_modules"),
            size_bytes: 1024 * 1024, // 1MB
            file_count: 100,
            dir_count: 10,
            is_valid: true,
            cache_type: "node_modules".to_string(),
            id: "test-id".to_string(),
        };
        
        state.scan_results.push(result);
        state.root_directory = Some(PathBuf::from("/test"));
        
        state
    }

    #[test]
    fn test_main_view_actions_default() {
        let actions = MainViewActions::default();
        assert!(!actions.select_directory);
        assert!(!actions.start_scan);
        assert!(actions.type_toggles.is_empty());
    }

    #[test]
    fn test_settings_actions_default() {
        let actions = SettingsActions::default();
        assert!(actions.set_log_level.is_none());
        assert!(!actions.toggle_verbose);
        assert!(!actions.clear_logs);
    }
}
