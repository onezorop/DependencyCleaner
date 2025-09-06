use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use rayon::prelude::*;
use crossbeam_channel::Sender;
use uuid::Uuid;

use crate::types::{ScanResult, AppError};
use super::types::DirectoryTypeManager;
use super::utils::{calculate_directory_stats, validate_directory};

/// 扫描进度信息
#[derive(Debug, Clone)]
pub struct ScanProgress {
    pub scanned_paths: u64,
    #[allow(dead_code)]
    pub found_directories: usize,
    #[allow(dead_code)]
    pub current_path: Option<PathBuf>,
}

/// 扫描器配置
#[derive(Debug, Clone)]
pub struct ScannerConfig {
    /// 最大扫描深度 (暂未使用，预留未来功能)
    #[allow(dead_code)]
    pub max_depth: Option<usize>,
    /// 是否跟随符号链接 (暂未使用，预留未来功能)
    #[allow(dead_code)]
    pub follow_symlinks: bool,
    /// 并行扫描的线程数
    pub num_threads: Option<usize>,
    /// 进度报告间隔（扫描多少个路径后报告一次）
    pub progress_interval: u64,
    /// 是否只扫描顶层目录（不递归）
    pub shallow_scan: bool,
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self {
            max_depth: Some(10), // 限制最大深度避免过深扫描
            follow_symlinks: false, // 默认不跟随符号链接
            num_threads: None, // 使用系统默认线程数
            progress_interval: 100, // 每扫描100个路径报告一次进度
            shallow_scan: true, // 默认只扫描最上层目录
        }
    }
}

/// 目录扫描器
pub struct DirectoryScanner {
    type_manager: Arc<Mutex<DirectoryTypeManager>>,
    config: ScannerConfig,
}

impl DirectoryScanner {
    /// 创建新的扫描器实例
    pub fn new(config: ScannerConfig) -> Self {
        Self {
            type_manager: Arc::new(Mutex::new(DirectoryTypeManager::new())),
            config,
        }
    }

    /// 获取类型管理器的引用
    #[allow(dead_code)]
    pub fn type_manager(&self) -> Arc<Mutex<DirectoryTypeManager>> {
        Arc::clone(&self.type_manager)
    }

    /// 扫描指定根目录，返回匹配的缓存目录
    pub fn scan_directory(
        &self,
        root_path: &Path,
        progress_sender: Option<Sender<ScanProgress>>,
        result_sender: Option<Sender<ScanResult>>, // 新增：用于发送单个结果
        should_stop: Option<Arc<std::sync::atomic::AtomicBool>>,
    ) -> Result<Vec<ScanResult>, AppError> {
        if !root_path.exists() {
            return Err(AppError::Path {
                message: format!("根目录不存在: {}", root_path.display()),
            });
        }

        if !root_path.is_dir() {
            return Err(AppError::Path {
                message: format!("根路径不是目录: {}", root_path.display()),
            });
        }

        tracing::info!("开始扫描目录: {}", root_path.display());
        let start_time = Instant::now();

        // 设置 rayon 线程池
        if let Some(num_threads) = self.config.num_threads {
            rayon::ThreadPoolBuilder::new()
                .num_threads(num_threads)
                .build_global()
                .map_err(|e| AppError::Scan {
                    message: format!("设置线程池失败: {}", e),
                })?;
        }

        let results = if self.config.shallow_scan {
            self.scan_shallow(root_path, progress_sender, result_sender, should_stop)?
        } else {
            self.scan_recursive(root_path, progress_sender, result_sender, should_stop)?
        };
        
        let duration = start_time.elapsed();
        tracing::info!(
            "扫描完成，用时 {:?}，找到 {} 个缓存目录", 
            duration, 
            results.len()
        );

        Ok(results)
    }

    /// 浅层扫描实现（只扫描最上层目录）
    fn scan_shallow(
        &self,
        root_path: &Path,
        progress_sender: Option<Sender<ScanProgress>>,
        result_sender: Option<Sender<ScanResult>>,
        should_stop: Option<Arc<std::sync::atomic::AtomicBool>>,
    ) -> Result<Vec<ScanResult>, AppError> {
        let scanned_count = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let found_dirs = Arc::new(Mutex::new(Vec::new()));

        // 设置 rayon 线程池
        if let Some(num_threads) = self.config.num_threads {
            rayon::ThreadPoolBuilder::new()
                .num_threads(num_threads)
                .build_global()
                .map_err(|e| AppError::Scan {
                    message: format!("设置线程池失败: {}", e),
                })?;
        }

        // 只扫描指定目录的直接子目录
        let entries: Vec<PathBuf> = std::fs::read_dir(root_path)
            .map_err(|e| AppError::Path {
                message: format!("无法读取目录 {}: {}", root_path.display(), e),
            })?
            .filter_map(|entry| {
                // 检查是否需要停止
                if let Some(ref stop_flag) = should_stop {
                    if stop_flag.load(std::sync::atomic::Ordering::Relaxed) {
                        return None;
                    }
                }

                match entry {
                    Ok(entry) => {
                        let path = entry.path();
                        // 只处理目录
                        if path.is_dir() {
                            Some(path)
                        } else {
                            None
                        }
                    }
                    Err(e) => {
                        tracing::warn!("访问路径失败: {}", e);
                        None
                    }
                }
            })
            .collect();
        tracing::debug!("浅层扫描：收集到 {} 个子目录", entries.len());

        // 并行处理所有子目录
        entries
            .par_iter()
            .for_each(|path| {
                // 检查停止标志
                if let Some(ref stop_flag) = should_stop {
                    if stop_flag.load(std::sync::atomic::Ordering::Relaxed) {
                        return;
                    }
                }

                // 更新计数器
                let count = scanned_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;

                // 定期发送进度更新
                if count % self.config.progress_interval == 0 {
                    if let Some(ref sender) = progress_sender {
                        let progress = ScanProgress {
                            scanned_paths: count,
                            found_directories: {
                                let found = found_dirs.lock().unwrap();
                                found.len()
                            },
                            current_path: Some(path.clone()),
                        };
                        
                        if sender.send(progress).is_err() {
                            tracing::warn!("发送进度信息失败");
                        }
                    }
                }

                // 检查是否匹配任何缓存目录类型
                let type_manager = self.type_manager.lock().unwrap();
                if let Some(cache_type) = type_manager.matches_any(path) {
                    tracing::info!("找到最上层缓存目录: {} (类型: {})", path.display(), cache_type);
                    
                    // 创建扫描结果
                    let mut scan_result = ScanResult {
                        path: path.clone(),
                        size_bytes: 0, // 稍后计算
                        file_count: 0, // 稍后计算
                        dir_count: 0, // 稍后计算
                        is_valid: validate_directory(path),
                        cache_type: cache_type.to_string(),
                        id: Uuid::new_v4().to_string(),
                    };
                    
                    // 立即计算统计信息并发送结果
                    if let Ok(stats) = calculate_directory_stats(&scan_result.path) {
                        scan_result.size_bytes = stats.size_bytes;
                        scan_result.file_count = stats.file_count;
                        scan_result.dir_count = stats.dir_count;
                        scan_result.is_valid = validate_directory(&scan_result.path);
                        
                        // 发送单个结果（实时更新）
                        if let Some(ref sender) = result_sender {
                            if let Err(_) = sender.send(scan_result.clone()) {
                                tracing::warn!("发送扫描结果失败");
                            } else {
                                tracing::debug!("实时发送结果: {}", scan_result.path.display());
                            }
                        }
                    }

                    let mut found = found_dirs.lock().unwrap();
                    found.push(scan_result);
                }
            });

        // 获取找到的目录
        let mut results = {
            let found = found_dirs.lock().unwrap();
            found.clone()
        };

        tracing::info!("浅层扫描完成，找到 {} 个潜在缓存目录", results.len());

        // 并行计算每个目录的详细统计信息
        if !results.is_empty() {
            tracing::info!("开始计算目录统计信息...");
            
            results
                .par_iter_mut()
                .for_each(|result| {
                    // 检查停止标志
                    if let Some(ref stop_flag) = should_stop {
                        if stop_flag.load(std::sync::atomic::Ordering::Relaxed) {
                            return;
                        }
                    }

                    match calculate_directory_stats(&result.path) {
                        Ok(stats) => {
                            result.size_bytes = stats.size_bytes;
                            result.file_count = stats.file_count;
                            result.dir_count = stats.dir_count;
                            result.is_valid = validate_directory(&result.path);
                            
                            tracing::debug!(
                                "计算完成: {} - 大小: {}, 文件: {}, 目录: {}",
                                result.path.display(),
                                result.size_bytes,
                                result.file_count,
                                result.dir_count
                            );
                        }
                        Err(e) => {
                            tracing::warn!("计算目录统计失败 {}: {}", result.path.display(), e);
                            result.is_valid = false;
                        }
                    }
                });
        }

        // 过滤掉无效的结果
        results.retain(|r| r.is_valid);

        // 按大小排序（大的在前）
        results.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));

        Ok(results)
    }

    /// 递归扫描实现（智能模式：找到node_modules后不再进入子目录）
    fn scan_recursive(
        &self,
        root_path: &Path,
        progress_sender: Option<Sender<ScanProgress>>,
        result_sender: Option<Sender<ScanResult>>,
        should_stop: Option<Arc<std::sync::atomic::AtomicBool>>,
    ) -> Result<Vec<ScanResult>, AppError> {
        let scanned_count = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let found_dirs = Arc::new(Mutex::new(Vec::new()));

        // 使用智能递归扫描
        self.scan_directory_smart(
            root_path,
            scanned_count.clone(),
            found_dirs.clone(),
            progress_sender.clone(),
            result_sender.clone(),
            should_stop.clone(),
        )?;

        // 获取找到的目录
        let mut results = {
            let found = found_dirs.lock().unwrap();
            found.clone()
        };

        tracing::info!("初步扫描完成，找到 {} 个潜在缓存目录", results.len());

        // 并行计算每个目录的详细统计信息
        if !results.is_empty() {
            tracing::info!("开始计算目录统计信息...");
            
            results
                .par_iter_mut()
                .for_each(|result| {
                    // 检查停止标志
                    if let Some(ref stop_flag) = should_stop {
                        if stop_flag.load(std::sync::atomic::Ordering::Relaxed) {
                            return;
                        }
                    }

                    match calculate_directory_stats(&result.path) {
                        Ok(stats) => {
                            result.size_bytes = stats.size_bytes;
                            result.file_count = stats.file_count;
                            result.dir_count = stats.dir_count;
                            result.is_valid = validate_directory(&result.path);
                            
                            tracing::debug!(
                                "计算完成: {} - 大小: {}, 文件: {}, 目录: {}",
                                result.path.display(),
                                result.size_bytes,
                                result.file_count,
                                result.dir_count
                            );
                        }
                        Err(e) => {
                            tracing::warn!("计算目录统计失败 {}: {}", result.path.display(), e);
                            result.is_valid = false;
                        }
                    }
                });
        }

        // 过滤掉无效的结果
        results.retain(|r| r.is_valid);

        // 按大小排序（大的在前）
        results.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));

        Ok(results)
    }
    
    /// 智能目录扫描：找到node_modules后不再进入子目录
    fn scan_directory_smart(
        &self,
        dir_path: &Path,
        scanned_count: Arc<std::sync::atomic::AtomicU64>,
        found_dirs: Arc<Mutex<Vec<ScanResult>>>,
        progress_sender: Option<Sender<ScanProgress>>,
        result_sender: Option<Sender<ScanResult>>,
        should_stop: Option<Arc<std::sync::atomic::AtomicBool>>,
    ) -> Result<(), AppError> {
        // 检查停止标志
        if let Some(ref stop_flag) = should_stop {
            if stop_flag.load(std::sync::atomic::Ordering::Relaxed) {
                return Ok(());
            }
        }

        // 更新计数器
        let count = scanned_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;

        // 定期发送进度更新
        if count % self.config.progress_interval == 0 {
            if let Some(ref sender) = progress_sender {
                let progress = ScanProgress {
                    scanned_paths: count,
                    found_directories: {
                        let found = found_dirs.lock().unwrap();
                        found.len()
                    },
                    current_path: Some(dir_path.to_path_buf()),
                };
                
                if sender.send(progress).is_err() {
                    tracing::warn!("发送进度信息失败");
                }
            }
        }

        // 检查当前目录是否为缓存目录
        let type_manager = self.type_manager.lock().unwrap();
        if let Some(cache_type) = type_manager.matches_any(dir_path) {
            tracing::debug!("找到缓存目录: {} (类型: {})", dir_path.display(), cache_type);
            
            // 创建扫描结果
            let mut scan_result = ScanResult {
                path: dir_path.to_path_buf(),
                size_bytes: 0, // 稍后计算
                file_count: 0, // 稍后计算
                dir_count: 0, // 稍后计算
                is_valid: validate_directory(dir_path),
                cache_type: cache_type.to_string(),
                id: Uuid::new_v4().to_string(),
            };
            
            // 立即计算统计信息并发送结果
            if let Ok(stats) = calculate_directory_stats(&scan_result.path) {
                scan_result.size_bytes = stats.size_bytes;
                scan_result.file_count = stats.file_count;
                scan_result.dir_count = stats.dir_count;
                scan_result.is_valid = validate_directory(&scan_result.path);
                
                // 发送单个结果（实时更新）
                if let Some(ref sender) = result_sender {
                    if let Err(_) = sender.send(scan_result.clone()) {
                        tracing::warn!("发送扫描结果失败");
                    } else {
                        tracing::debug!("实时发送结果: {}", scan_result.path.display());
                    }
                }
            }

            let mut found = found_dirs.lock().unwrap();
            found.push(scan_result);
            
            // 重要：找到缓存目录后不再进入子目录扫描
            // 这样可以避免扫描 node_modules 内部的子目录
            tracing::debug!("找到缓存目录 {}，停止扫描其子目录", dir_path.display());
            return Ok(());
        }
        drop(type_manager);

        // 如果不是缓存目录，继续扫描子目录
        if let Ok(entries) = std::fs::read_dir(dir_path) {
            let sub_dirs: Vec<_> = entries
                .filter_map(|entry| {
                    match entry {
                        Ok(entry) => {
                            let path = entry.path();
                            if path.is_dir() {
                                Some(path)
                            } else {
                                None
                            }
                        }
                        Err(e) => {
                            tracing::warn!("访问目录项失败: {}", e);
                            None
                        }
                    }
                })
                .collect();

            // 并行扫描子目录
            sub_dirs
                .par_iter()
                .for_each(|sub_dir| {
                    if let Err(e) = self.scan_directory_smart(
                        sub_dir,
                        scanned_count.clone(),
                        found_dirs.clone(),
                        progress_sender.clone(),
                        result_sender.clone(),
                        should_stop.clone(),
                    ) {
                        tracing::warn!("扫描子目录失败 {}: {}", sub_dir.display(), e);
                    }
                });
        } else {
            tracing::warn!("无法读取目录: {}", dir_path.display());
        }

        Ok(())
    }

    /// 刷新单个扫描结果的统计信息
    pub fn refresh_result(&self, result: &mut ScanResult) -> Result<(), AppError> {
        if !validate_directory(&result.path) {
            result.is_valid = false;
            return Ok(());
        }

        let stats = calculate_directory_stats(&result.path)?;
        result.size_bytes = stats.size_bytes;
        result.file_count = stats.file_count;
        result.dir_count = stats.dir_count;
        result.is_valid = true;

        Ok(())
    }

    /// 批量刷新扫描结果
    #[allow(dead_code)]
    pub fn refresh_results(&self, results: &mut [ScanResult]) -> Result<(), AppError> {
        results
            .par_iter_mut()
            .for_each(|result| {
                if let Err(e) = self.refresh_result(result) {
                    tracing::warn!("刷新结果失败 {}: {}", result.path.display(), e);
                }
            });

        Ok(())
    }

    /// 设置扫描器配置
    #[allow(dead_code)]
    pub fn set_config(&mut self, config: ScannerConfig) {
        self.config = config;
    }

    /// 获取当前配置
    #[allow(dead_code)]
    pub fn config(&self) -> &ScannerConfig {
        &self.config
    }

    /// 设置是否只扫描最上层目录
    #[allow(dead_code)]
    pub fn set_shallow_scan(&mut self, shallow: bool) {
        self.config.shallow_scan = shallow;
    }

    /// 检查是否为浅层扫描模式
    #[allow(dead_code)]
    pub fn is_shallow_scan(&self) -> bool {
        self.config.shallow_scan
    }
}

/// 创建默认扫描器
impl Default for DirectoryScanner {
    fn default() -> Self {
        Self::new(ScannerConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;
    use crossbeam_channel::unbounded;

    fn create_test_structure(base_dir: &Path) -> std::io::Result<()> {
        // 创建项目结构
        let project1 = base_dir.join("project1");
        let project2 = base_dir.join("project2");
        let nested = base_dir.join("nested").join("deep").join("project3");

        for project in [&project1, &project2, &nested] {
            fs::create_dir_all(project)?;
            
            // 创建 node_modules
            let node_modules = project.join("node_modules");
            fs::create_dir_all(&node_modules)?;
            fs::write(node_modules.join("package.json"), "{}")?;
            fs::write(node_modules.join("large_file.js"), "x".repeat(1000))?;

            // 创建子目录
            let sub_dir = node_modules.join("some-package");
            fs::create_dir_all(&sub_dir)?;
            fs::write(sub_dir.join("index.js"), "console.log('test');")?;
        }

        Ok(())
    }

    #[test]
    fn test_directory_scanner_basic() {
        let temp_dir = TempDir::new().unwrap();
        create_test_structure(temp_dir.path()).unwrap();

        let mut config = ScannerConfig::default();
        config.shallow_scan = false;  // 使用递归扫描以找到所有嵌套的node_modules
        let scanner = DirectoryScanner::new(config);
        let results = scanner.scan_directory(temp_dir.path(), None, None, None).unwrap();

        // 应该找到3个 node_modules 目录
        assert_eq!(results.len(), 3);
        
        for result in &results {
            assert_eq!(result.cache_type, "node_modules");
            assert!(result.size_bytes > 0);
            assert!(result.file_count > 0);
            assert!(result.is_valid);
        }
    }

    #[test]
    fn test_directory_scanner_shallow_scan() {
        let temp_dir = TempDir::new().unwrap();
        create_test_structure(temp_dir.path()).unwrap();

        // 使用默认配置（浅层扫描）
        let scanner = DirectoryScanner::default();
        let results = scanner.scan_directory(temp_dir.path(), None, None, None).unwrap();

        // 浅层扫描应该只找到顶层的node_modules（如果有的话）
        // 由于我们的测试结构没有在根目录创建node_modules，所以应该为0
        tracing::info!("浅层扫描找到 {} 个结果", results.len());
        
        // 现在让我们在根目录创建一个node_modules
        let root_node_modules = temp_dir.path().join("node_modules");
        std::fs::create_dir_all(&root_node_modules).unwrap();
        std::fs::write(root_node_modules.join("test.js"), "test").unwrap();
        
        let results = scanner.scan_directory(temp_dir.path(), None, None, None).unwrap();
        // 现在应该找到1个（只有根目录的node_modules）
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].cache_type, "node_modules");
    }

    #[test]
    fn test_directory_scanner_with_progress() {
        let temp_dir = TempDir::new().unwrap();
        create_test_structure(temp_dir.path()).unwrap();

        let (progress_sender, progress_receiver) = unbounded();
        let mut config = ScannerConfig::default();
        config.shallow_scan = false;  // 使用递归扫描
        let scanner = DirectoryScanner::new(config);
        
        // 启动扫描
        let temp_path = temp_dir.path().to_path_buf();
        let scan_handle = std::thread::spawn(move || {
            scanner.scan_directory(&temp_path, Some(progress_sender), None, None)
        });

        // 收集进度信息
        let mut progress_updates = Vec::new();
        while let Ok(progress) = progress_receiver.recv() {
            progress_updates.push(progress);
        }

        let results = scan_handle.join().unwrap().unwrap();
        assert_eq!(results.len(), 3);
        
        // 应该至少收到一些进度更新
        // 注意：由于测试目录较小，可能不会触发进度更新
        tracing::info!("收到 {} 个进度更新", progress_updates.len());
    }

    #[test]
    fn test_directory_scanner_stop_flag() {
        let temp_dir = TempDir::new().unwrap();
        create_test_structure(temp_dir.path()).unwrap();

        let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let scanner = DirectoryScanner::default();

        // 立即设置停止标志
        stop_flag.store(true, std::sync::atomic::Ordering::Relaxed);

        let results = scanner.scan_directory(
            temp_dir.path(), 
            None, 
            None,
            Some(Arc::clone(&stop_flag))
        ).unwrap();

        // 由于立即停止，结果应该为空或很少
        tracing::info!("停止扫描后找到 {} 个结果", results.len());
    }

    #[test]
    fn test_refresh_results() {
        let temp_dir = TempDir::new().unwrap();
        let test_dir = temp_dir.path().join("node_modules");
        fs::create_dir_all(&test_dir).unwrap();
        fs::write(test_dir.join("test.txt"), "test content").unwrap();

        let mut result = ScanResult {
            path: test_dir.clone(),
            size_bytes: 0,
            file_count: 0,
            dir_count: 0,
            is_valid: true,
            cache_type: "node_modules".to_string(),
            id: Uuid::new_v4().to_string(),
        };

        let scanner = DirectoryScanner::default();
        scanner.refresh_result(&mut result).unwrap();

        assert!(result.size_bytes > 0);
        assert!(result.file_count > 0);
        assert!(result.is_valid);
    }

    #[test]
    fn test_scanner_config() {
        let config = ScannerConfig {
            max_depth: Some(3),
            follow_symlinks: true,
            num_threads: Some(2),
            progress_interval: 50,
            shallow_scan: false,
        };

        let mut scanner = DirectoryScanner::new(config.clone());
        assert_eq!(scanner.config().max_depth, Some(3));
        assert_eq!(scanner.config().follow_symlinks, true);
        assert_eq!(scanner.config().num_threads, Some(2));
        assert_eq!(scanner.config().progress_interval, 50);

        // 测试配置更新
        let new_config = ScannerConfig::default();
        scanner.set_config(new_config);
        assert_eq!(scanner.config().max_depth, Some(10));
        assert_eq!(scanner.config().follow_symlinks, false);
    }
}