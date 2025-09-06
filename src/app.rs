use eframe::{egui, App, Frame};
use std::sync::Arc;

use crate::types::{AppState, ScanStatus, DeleteStatus};
use crate::task::{BackgroundTaskManager, TaskResult};
use crate::scanner::ScannerConfig;
use crate::logging::{LogManager, LogEntry};
use crate::ui::{
    render_main_view, render_status_bar,
    render_delete_confirmation_dialog, render_log_viewer,
    render_about_window, render_settings_window,
    MainViewActions, SettingsActions,
};

/// 主应用结构
pub struct DependencyCleanerApp {
    /// 应用状态
    app_state: AppState,
    /// 后台任务管理器
    task_manager: Arc<BackgroundTaskManager>,
    /// 当前运行的任务ID
    current_scan_task: Option<String>,
    current_delete_task: Option<String>,
    /// UI状态
    ui_state: UIState,
}

/// UI状态
#[derive(Debug, Default)]
struct UIState {
    show_delete_confirmation: bool,
    show_log_viewer: bool,
    show_about: bool,
    show_settings: bool,
    log_entries: Vec<LogEntry>,
}

impl DependencyCleanerApp {
    /// 创建新的应用实例
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // 初始化日志系统
        if let Err(e) = crate::logging::init_logging() {
            eprintln!("初始化日志系统失败: {}", e);
        }

        crate::app_log!(info, "依赖清理器启动");

        let task_manager = Arc::new(BackgroundTaskManager::new());

        Self {
            app_state: AppState::default(),
            task_manager,
            current_scan_task: None,
            current_delete_task: None,
            ui_state: UIState::default(),
        }
    }

    /// 处理文件夹选择
    fn handle_directory_selection(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.app_state.root_directory = Some(path);
            crate::app_log!(info, "选择根目录: {:?}", self.app_state.root_directory);
            
            // 立即清空表格内容
            self.app_state.scan_results.clear();
            self.app_state.selected_items.clear();
            self.app_state.scan_status = ScanStatus::Idle;
            crate::app_log!(info, "清空表格内容，准备扫描新目录");
            
            // 自动开始扫描
            self.start_scan();
        }
    }

    /// 开始扫描
    fn start_scan(&mut self) {
        if let Some(ref root_path) = self.app_state.root_directory {
            let mut config = ScannerConfig::default();
            // 使用新的扫描策略：找到node_modules后不再进入子目录
            config.shallow_scan = false; // 使用递归扫描，但在扫描器内部处理停止递归
            
            match self.task_manager.submit_scan_task(root_path.clone(), config) {
                Ok(task_id) => {
                    self.current_scan_task = Some(task_id);
                    self.app_state.scan_status = ScanStatus::Scanning { scanned_paths: 0 };
                    self.app_state.scan_results.clear();
                    self.app_state.selected_items.clear();
                    
                    crate::app_log!(info, "开始扫描任务（智能模式：找到node_modules后不再进入子目录）");
                }
                Err(e) => {
                    self.app_state.scan_status = ScanStatus::Error(e.to_string());
                    crate::app_log!(error, "启动扫描失败: {}", e);
                }
            }
        }
    }

    /// 取消扫描
    fn cancel_scan(&mut self) {
        if let Some(ref task_id) = self.current_scan_task {
            if let Err(e) = self.task_manager.cancel_task(task_id) {
                crate::app_log!(error, "取消扫描失败: {}", e);
            } else {
                self.app_state.scan_status = ScanStatus::Idle;
                self.current_scan_task = None;
                crate::app_log!(info, "扫描已取消");
            }
        }
    }

    /// 开始删除选中项
    fn start_delete(&mut self) {
        if self.app_state.selected_items.is_empty() {
            return;
        }

        let selected_results: Vec<_> = self.app_state.scan_results
            .iter()
            .filter(|result| self.app_state.selected_items.contains(&result.id))
            .cloned()
            .collect();

        if selected_results.is_empty() {
            return;
        }

        match self.task_manager.submit_delete_task(selected_results.clone()) {
            Ok(task_id) => {
                self.current_delete_task = Some(task_id);
                self.app_state.delete_status = DeleteStatus::Deleting {
                    total: selected_results.len(),
                    completed: 0,
                    current_path: None,
                };

                crate::app_log!(info, "开始删除 {} 个项目", selected_results.len());
            }
            Err(e) => {
                self.app_state.delete_status = DeleteStatus::Error(e.to_string());
                crate::app_log!(error, "启动删除失败: {}", e);
            }
        }
    }

    /// 处理主界面操作（集成菜单功能）
    fn handle_main_view_actions(&mut self, actions: MainViewActions, _frame: &mut Frame) {
        if actions.select_directory {
            self.handle_directory_selection();
        }

        if actions.start_scan {
            self.start_scan();
        }

        if actions.cancel_scan {
            self.cancel_scan();
        }

        if actions.delete_selected {
            // 显示确认对话框
            self.ui_state.show_delete_confirmation = true;
        }

        if actions.select_all {
            self.app_state.select_all();
        }

        if actions.clear_selection {
            self.app_state.clear_selection();
        }

        if actions.toggle_verbose_logging {
            let verbose = !self.app_state.enable_verbose_logging;
            self.app_state.enable_verbose_logging = verbose;
            LogManager::instance().set_verbose(verbose);
            crate::app_log!(info, "详细日志: {}", if verbose { "启用" } else { "禁用" });
        }

        // 处理类型切换
        for (type_name, enabled) in actions.type_toggles {
            self.app_state.supported_types.insert(type_name.clone(), enabled);
            crate::app_log!(info, "扫描类型 {} : {}", type_name, if enabled { "启用" } else { "禁用" });
        }

        // 处理项目选择
        for (item_id, selected) in actions.item_selections {
            if selected {
                self.app_state.selected_items.insert(item_id);
            } else {
                self.app_state.selected_items.remove(&item_id);
            }
        }
        
        // 集成的菜单功能处理
        if actions.quit {
            // 跨平台退出处理
            crate::app_log!(info, "用户请求退出应用");
            std::process::exit(0);
        }

        if actions.show_logs {
            self.ui_state.show_log_viewer = true;
        }

        if actions.show_settings {
            self.ui_state.show_settings = true;
        }
        
        // 处理语言变更
        if let Some(new_language) = actions.change_language {
            self.app_state.i18n.set_language(new_language);
            crate::app_log!(info, "语言变更为: {}", new_language.display_name());
        }

        if actions.show_about {
            self.ui_state.show_about = true;
        }
    }

    // 原菜单操作处理函数已移除，功能集成到 handle_main_view_actions 中

    /// 处理设置操作
    fn handle_settings_actions(&mut self, actions: SettingsActions) {
        if let Some(level) = actions.set_log_level {
            LogManager::instance().set_level(level);
            crate::app_log!(info, "日志级别设置为: {}", level);
        }

        if actions.toggle_verbose {
            let verbose = !self.app_state.enable_verbose_logging;
            self.app_state.enable_verbose_logging = verbose;
            LogManager::instance().set_verbose(verbose);
        }

        if actions.clear_logs {
            LogManager::instance().clear_logs();
            self.ui_state.log_entries.clear();
            crate::app_log!(info, "日志已清除");
        }
        
        // 处理语言变更
        if let Some(new_language) = actions.selected_language {
            self.app_state.i18n.set_language(new_language);
            crate::app_log!(info, "语言设置为: {}", new_language.display_name());
        }
    }

    /// 处理后台任务结果
    fn handle_task_results(&mut self) {
        let results = self.task_manager.poll_results();
        
        for (_task_id, result) in results {
            match result {
                TaskResult::ScanCompleted(scan_results) => {
                    self.app_state.scan_results = scan_results;
                    self.app_state.scan_status = ScanStatus::Completed {
                        total_found: self.app_state.scan_results.len(),
                    };
                    self.current_scan_task = None;
                    
                    // 扫描完成后默认全选所有结果
                    self.app_state.selected_items = self.app_state.scan_results
                        .iter()
                        .map(|r| r.id.clone())
                        .collect();
                    
                    crate::app_log!(info, "扫描完成，找到 {} 个缓存目录", self.app_state.scan_results.len());
                }

                TaskResult::ScanProgress(progress) => {
                    self.app_state.scan_status = ScanStatus::Scanning {
                        scanned_paths: progress.scanned_paths,
                    };
                }
                
                TaskResult::ScanResultFound(scan_result) => {
                    // 实时添加扫描结果到表格
                    self.app_state.scan_results.push(scan_result.clone());
                    // 默认选中新发现的结果
                    self.app_state.selected_items.insert(scan_result.id.clone());
                    
                    crate::app_log!(info, "实时添加扫描结果: {} (大小: {})", 
                        scan_result.path.display(), 
                        crate::types::format_bytes(scan_result.size_bytes)
                    );
                }

                TaskResult::ScanError(error) => {
                    self.app_state.scan_status = ScanStatus::Error(error.clone());
                    self.current_scan_task = None;
                    crate::app_log!(error, "扫描错误: {}", error);
                }

                TaskResult::DeleteCompleted { total, success, failed, deleted_ids } => {
                    self.app_state.delete_status = DeleteStatus::Completed {
                        total,
                        success,
                        failed,
                    };
                    self.current_delete_task = None;

                    // 从结果中移除已删除的项目
                    self.app_state.remove_deleted_items(&deleted_ids);
                    
                    crate::app_log!(info, "删除完成：成功 {}, 失败 {}", success, failed);
                }

                TaskResult::DeleteProgress { total, completed, current_path } => {
                    self.app_state.delete_status = DeleteStatus::Deleting {
                        total,
                        completed,
                        current_path,
                    };
                }

                TaskResult::DeleteError(error) => {
                    self.app_state.delete_status = DeleteStatus::Error(error.clone());
                    self.current_delete_task = None;
                    crate::app_log!(error, "删除错误: {}", error);
                }
            }
        }
    }

    /// 更新日志条目
    fn update_log_entries(&mut self) {
        if self.ui_state.show_log_viewer {
            self.ui_state.log_entries = LogManager::instance().get_log_entries();
        }
    }
}

impl App for DependencyCleanerApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut Frame) {
        // 处理后台任务结果
        self.handle_task_results();

        // 更新日志条目
        self.update_log_entries();

        // 渲染主界面（集成了原菜单栏功能）
        let main_actions = render_main_view(ctx, &mut self.app_state);
        self.handle_main_view_actions(main_actions, frame);

        // 渲染状态栏
        render_status_bar(ctx, &self.app_state);

        // 渲染对话框和窗口
        if self.ui_state.show_delete_confirmation {
            let confirmed = render_delete_confirmation_dialog(
                ctx,
                &mut self.ui_state.show_delete_confirmation,
                self.app_state.selected_count(),
                self.app_state.selected_total_size(),
                &self.app_state.i18n,
            );

            if confirmed {
                self.start_delete();
            }
        }

        if self.ui_state.show_log_viewer {
            render_log_viewer(ctx, &mut self.ui_state.show_log_viewer, &self.ui_state.log_entries, &self.app_state.i18n);
        }

        if self.ui_state.show_about {
            render_about_window(ctx, &mut self.ui_state.show_about, &self.app_state.i18n);
        }

        if self.ui_state.show_settings {
            let settings_actions = render_settings_window(ctx, &mut self.ui_state.show_settings, &mut self.app_state);
            self.handle_settings_actions(settings_actions);
        }

        // 请求重绘以保持UI响应性
        ctx.request_repaint();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        crate::app_log!(info, "应用程序正在关闭...");
        
        // 取消所有正在运行的任务
        self.task_manager.cancel_all_running();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_creation() {
        // 创建虚拟的 CreationContext（测试环境下可能无法直接创建）
        // 这里只测试应用状态的初始化
        let app_state = AppState::default();
        
        assert!(app_state.root_directory.is_none());
        assert!(app_state.scan_results.is_empty());
        assert!(app_state.selected_items.is_empty());
        assert!(matches!(app_state.scan_status, ScanStatus::Idle));
        assert!(matches!(app_state.delete_status, DeleteStatus::Idle));
    }

    #[test]
    fn test_ui_state_default() {
        let ui_state = UIState::default();
        
        assert!(!ui_state.show_delete_confirmation);
        assert!(!ui_state.show_log_viewer);
        assert!(!ui_state.show_about);
        assert!(!ui_state.show_settings);
        assert!(ui_state.log_entries.is_empty());
    }
}