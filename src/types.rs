use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use crate::i18n::I18n;

/// 扫描结果信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    /// 完整路径
    pub path: PathBuf,
    /// 总字节数
    pub size_bytes: u64,
    /// 文件总数
    pub file_count: u64,
    /// 子目录数量
    pub dir_count: u64,
    /// 是否仍存在
    pub is_valid: bool,
    /// 类型标记
    pub cache_type: String,
    /// 唯一标识符
    pub id: String,
}

impl ScanResult {
    /// 格式化大小显示
    pub fn format_size(&self) -> String {
        format_bytes(self.size_bytes)
    }

    /// 获取父目录名称
    pub fn parent_name(&self) -> String {
        self.path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown")
            .to_string()
    }
}

/// 扫描状态
#[derive(Debug, Clone, PartialEq)]
pub enum ScanStatus {
    Idle,
    Scanning { scanned_paths: u64 },
    Completed { total_found: usize },
    Error(String),
}

impl ScanStatus {
    pub fn display_text(&self, i18n: &I18n) -> String {
        match self {
            ScanStatus::Idle => i18n.t("scan_idle").to_string(),
            ScanStatus::Scanning { scanned_paths } => {
                i18n.tf("scan_scanning", &[&scanned_paths.to_string()])
            },
            ScanStatus::Completed { total_found } => {
                i18n.tf("scan_completed", &[&total_found.to_string()])
            },
            ScanStatus::Error(err) => {
                i18n.tf("scan_error", &[err])
            },
        }
    }
}

/// 删除状态
#[derive(Debug, Clone, PartialEq)]
pub enum DeleteStatus {
    Idle,
    Deleting { 
        total: usize, 
        completed: usize,
        current_path: Option<PathBuf>,
    },
    Completed { 
        total: usize, 
        success: usize, 
        failed: usize 
    },
    Error(String),
}

impl DeleteStatus {
    pub fn display_text(&self, i18n: &I18n) -> String {
        match self {
            DeleteStatus::Idle => i18n.t("delete_idle").to_string(),
            DeleteStatus::Deleting { total, completed, current_path } => {
                if let Some(path) = current_path {
                    i18n.tf("delete_deleting_with_path", &[
                        &completed.to_string(), 
                        &total.to_string(), 
                        &path.display().to_string()
                    ])
                } else {
                    i18n.tf("delete_deleting", &[&completed.to_string(), &total.to_string()])
                }
            },
            DeleteStatus::Completed { total, success, failed } => {
                i18n.tf("delete_completed", &[
                    &success.to_string(), 
                    &failed.to_string(), 
                    &total.to_string()
                ])
            },
            DeleteStatus::Error(err) => {
                i18n.tf("delete_error", &[err])
            },
        }
    }
}

/// 应用状态
#[derive(Debug, Clone)]
pub struct AppState {
    pub root_directory: Option<PathBuf>,
    pub scan_results: Vec<ScanResult>,
    pub selected_items: std::collections::HashSet<String>,
    pub scan_status: ScanStatus,
    pub delete_status: DeleteStatus,
    pub enable_verbose_logging: bool,
    pub supported_types: std::collections::HashMap<String, bool>,
    pub i18n: I18n,
}

impl Default for AppState {
    fn default() -> Self {
        let mut supported_types = std::collections::HashMap::new();
        supported_types.insert("node_modules".to_string(), true);
        supported_types.insert("build".to_string(), false);
        supported_types.insert("target".to_string(), false);

        Self {
            root_directory: None,
            scan_results: Vec::new(),
            selected_items: std::collections::HashSet::new(),
            scan_status: ScanStatus::Idle,
            delete_status: DeleteStatus::Idle,
            enable_verbose_logging: false,
            supported_types,
            i18n: I18n::new(),
        }
    }
}

impl AppState {
    /// 获取选中项的总大小
    pub fn selected_total_size(&self) -> u64 {
        self.scan_results
            .iter()
            .filter(|result| self.selected_items.contains(&result.id))
            .map(|result| result.size_bytes)
            .sum()
    }

    /// 获取选中项的数量
    pub fn selected_count(&self) -> usize {
        self.selected_items.len()
    }

    /// 获取总统计信息
    pub fn total_stats(&self) -> (usize, u64) {
        let count = self.scan_results.len();
        let size = self.scan_results.iter().map(|r| r.size_bytes).sum();
        (count, size)
    }

    /// 清除选中项
    pub fn clear_selection(&mut self) {
        self.selected_items.clear();
    }

    /// 全选
    pub fn select_all(&mut self) {
        self.selected_items = self.scan_results.iter().map(|r| r.id.clone()).collect();
    }

    /// 移除已删除的项目
    pub fn remove_deleted_items(&mut self, deleted_ids: &[String]) {
        self.scan_results.retain(|r| !deleted_ids.contains(&r.id));
        for id in deleted_ids {
            self.selected_items.remove(id);
        }
    }
}

/// 应用错误类型
#[derive(Error, Debug)]
pub enum AppError {
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("路径错误: {message}")]
    Path { message: String },
    
    #[error("扫描错误: {message}")]
    Scan { message: String },
    
    #[error("删除错误: {message}")]
    Delete { message: String },
    
    #[error("权限错误: {message}")]
    #[allow(dead_code)]
    Permission { message: String },
}

/// 格式化字节数为人类可读格式
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    const THRESHOLD: f64 = 1024.0;

    if bytes == 0 {
        return "0 B".to_string();
    }

    let bytes_f = bytes as f64;
    let exp = (bytes_f.ln() / THRESHOLD.ln()).floor() as usize;
    let exp = exp.min(UNITS.len() - 1);
    
    let size = bytes_f / THRESHOLD.powi(exp as i32);
    
    if exp == 0 {
        format!("{} {}", bytes, UNITS[exp])
    } else {
        format!("{:.1} {}", size, UNITS[exp])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
        assert_eq!(format_bytes(1024 * 1024 * 1024), "1.0 GB");
    }

    #[test]
    fn test_scan_status_display() {
        let i18n = I18n::new();
        assert_eq!(ScanStatus::Idle.display_text(&i18n), "空闲");
        assert_eq!(
            ScanStatus::Scanning { scanned_paths: 100 }.display_text(&i18n),
            "扫描中... (已扫描 100 个路径)"
        );
        assert_eq!(
            ScanStatus::Completed { total_found: 5 }.display_text(&i18n),
            "扫描完成 (共 5 个)"
        );
    }

    #[test]
    fn test_app_state_stats() {
        let mut state = AppState::default();
        
        // 添加测试数据
        let result1 = ScanResult {
            path: PathBuf::from("/test1/node_modules"),
            size_bytes: 1024,
            file_count: 10,
            dir_count: 2,
            is_valid: true,
            cache_type: "node_modules".to_string(),
            id: "test1".to_string(),
        };
        
        let result2 = ScanResult {
            path: PathBuf::from("/test2/node_modules"),
            size_bytes: 2048,
            file_count: 20,
            dir_count: 4,
            is_valid: true,
            cache_type: "node_modules".to_string(),
            id: "test2".to_string(),
        };

        state.scan_results.push(result1);
        state.scan_results.push(result2);
        state.selected_items.insert("test1".to_string());

        let (count, total_size) = state.total_stats();
        assert_eq!(count, 2);
        assert_eq!(total_size, 3072);

        assert_eq!(state.selected_count(), 1);
        assert_eq!(state.selected_total_size(), 1024);
    }
}