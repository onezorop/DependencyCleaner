use std::path::PathBuf;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread::{self, JoinHandle};
use crossbeam_channel::{Receiver, Sender, bounded, unbounded};
use rayon::prelude::*;

use crate::types::{ScanResult, AppError};
use crate::scanner::{DirectoryScanner, ScanProgress, ScannerConfig};
use crate::scanner::utils::safe_delete_directory;

/// 后台任务类型
#[derive(Debug, Clone)]
pub enum TaskType {
    Scan {
        root_path: PathBuf,
        config: ScannerConfig,
    },
    Delete {
        items: Vec<ScanResult>,
    },
}

/// 任务执行结果
#[derive(Debug, Clone)]
pub enum TaskResult {
    ScanCompleted(Vec<ScanResult>),
    ScanProgress(ScanProgress),
    ScanResultFound(ScanResult), // 扫描过程中发现单个结果
    ScanError(String),
    DeleteCompleted {
        total: usize,
        success: usize,
        failed: usize,
        deleted_ids: Vec<String>,
    },
    DeleteProgress {
        total: usize,
        completed: usize,
        current_path: Option<PathBuf>,
    },
    #[allow(dead_code)]
    DeleteError(String),
}

/// 任务状态
#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// 后台任务信息
#[derive(Debug, Clone)]
pub struct TaskInfo {
    #[allow(dead_code)]
    pub id: String,
    #[allow(dead_code)]
    pub task_type: TaskType,
    pub status: TaskStatus,
    #[allow(dead_code)]
    pub created_at: std::time::Instant,
    pub started_at: Option<std::time::Instant>,
    pub completed_at: Option<std::time::Instant>,
}

impl TaskInfo {
    pub fn new(id: String, task_type: TaskType) -> Self {
        Self {
            id,
            task_type,
            status: TaskStatus::Pending,
            created_at: std::time::Instant::now(),
            started_at: None,
            completed_at: None,
        }
    }

    #[allow(dead_code)]
    pub fn duration(&self) -> Option<std::time::Duration> {
        if let (Some(started), Some(completed)) = (self.started_at, self.completed_at) {
            Some(completed - started)
        } else if let Some(started) = self.started_at {
            Some(started.elapsed())
        } else {
            None
        }
    }
}

/// 后台任务管理器
pub struct BackgroundTaskManager {
    // 发送任务的通道
    task_sender: Sender<(String, TaskType)>,
    // 接收结果的通道
    result_receiver: Receiver<(String, TaskResult)>,
    // 控制停止的原子标志
    stop_flags: Arc<std::sync::Mutex<std::collections::HashMap<String, Arc<AtomicBool>>>>,
    // 任务信息存储
    tasks: Arc<std::sync::Mutex<std::collections::HashMap<String, TaskInfo>>>,
    // 工作线程句柄
    _worker_handle: JoinHandle<()>,
}

impl BackgroundTaskManager {
    /// 创建新的任务管理器
    pub fn new() -> Self {
        let (task_sender, task_receiver) = unbounded();
        let (result_sender, result_receiver) = unbounded();
        let stop_flags = Arc::new(std::sync::Mutex::new(std::collections::HashMap::new()));
        let tasks = Arc::new(std::sync::Mutex::new(std::collections::HashMap::new()));

        // 启动工作线程
        let worker_stop_flags = Arc::clone(&stop_flags);
        let worker_tasks = Arc::clone(&tasks);
        let worker_handle = thread::spawn(move || {
            Self::worker_loop(task_receiver, result_sender, worker_stop_flags, worker_tasks);
        });

        Self {
            task_sender,
            result_receiver,
            stop_flags,
            tasks,
            _worker_handle: worker_handle,
        }
    }

    /// 提交扫描任务
    pub fn submit_scan_task(
        &self, 
        root_path: PathBuf, 
        config: ScannerConfig
    ) -> Result<String, AppError> {
        let task_id = uuid::Uuid::new_v4().to_string();
        let task_type = TaskType::Scan { root_path, config };

        // 创建停止标志
        {
            let mut flags = self.stop_flags.lock().unwrap();
            flags.insert(task_id.clone(), Arc::new(AtomicBool::new(false)));
        }

        // 创建任务信息
        {
            let mut tasks = self.tasks.lock().unwrap();
            tasks.insert(task_id.clone(), TaskInfo::new(task_id.clone(), task_type.clone()));
        }

        // 发送任务
        self.task_sender.send((task_id.clone(), task_type))
            .map_err(|_| AppError::Scan {
                message: "无法提交扫描任务".to_string(),
            })?;

        tracing::info!("扫描任务已提交: {}", task_id);
        Ok(task_id)
    }

    /// 提交删除任务
    pub fn submit_delete_task(&self, items: Vec<ScanResult>) -> Result<String, AppError> {
        let task_id = uuid::Uuid::new_v4().to_string();
        let items_len = items.len();
        let task_type = TaskType::Delete { items };

        // 创建停止标志
        {
            let mut flags = self.stop_flags.lock().unwrap();
            flags.insert(task_id.clone(), Arc::new(AtomicBool::new(false)));
        }

        // 创建任务信息
        {
            let mut tasks = self.tasks.lock().unwrap();
            tasks.insert(task_id.clone(), TaskInfo::new(task_id.clone(), task_type.clone()));
        }

        // 发送任务
        self.task_sender.send((task_id.clone(), task_type))
            .map_err(|_| AppError::Delete {
                message: "无法提交删除任务".to_string(),
            })?;

        tracing::info!("删除任务已提交: {} (删除 {} 个项目)", task_id, items_len);
        Ok(task_id)
    }

    /// 取消任务
    pub fn cancel_task(&self, task_id: &str) -> Result<(), AppError> {
        // 设置停止标志
        {
            let flags = self.stop_flags.lock().unwrap();
            if let Some(stop_flag) = flags.get(task_id) {
                stop_flag.store(true, Ordering::Relaxed);
            }
        }

        // 更新任务状态
        {
            let mut tasks = self.tasks.lock().unwrap();
            if let Some(task) = tasks.get_mut(task_id) {
                task.status = TaskStatus::Cancelled;
                task.completed_at = Some(std::time::Instant::now());
            }
        }

        tracing::info!("任务已取消: {}", task_id);
        Ok(())
    }

    /// 检查任务结果
    pub fn poll_results(&self) -> Vec<(String, TaskResult)> {
        let mut results = Vec::new();
        while let Ok(result) = self.result_receiver.try_recv() {
            results.push(result);
        }
        results
    }

    /// 等待任务结果（阻塞）
    #[allow(dead_code)]
    pub fn wait_for_result(&self) -> Option<(String, TaskResult)> {
        self.result_receiver.recv().ok()
    }

    /// 获取任务信息
    #[allow(dead_code)]
    pub fn get_task_info(&self, task_id: &str) -> Option<TaskInfo> {
        let tasks = self.tasks.lock().unwrap();
        tasks.get(task_id).cloned()
    }

    /// 获取所有任务信息
    #[allow(dead_code)]
    pub fn get_all_tasks(&self) -> Vec<TaskInfo> {
        let tasks = self.tasks.lock().unwrap();
        tasks.values().cloned().collect()
    }

    /// 清理已完成的任务
    #[allow(dead_code)]
    pub fn cleanup_completed_tasks(&self) {
        let mut tasks = self.tasks.lock().unwrap();
        let mut stop_flags = self.stop_flags.lock().unwrap();
        
        let completed_ids: Vec<_> = tasks
            .iter()
            .filter(|(_, task)| {
                matches!(task.status, TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Cancelled)
            })
            .map(|(id, _)| id.clone())
            .collect();

        for id in completed_ids {
            tasks.remove(&id);
            stop_flags.remove(&id);
        }

        tracing::debug!("清理了 {} 个已完成的任务", tasks.len());
    }

    /// 工作线程主循环
    fn worker_loop(
        task_receiver: Receiver<(String, TaskType)>,
        result_sender: Sender<(String, TaskResult)>,
        stop_flags: Arc<std::sync::Mutex<std::collections::HashMap<String, Arc<AtomicBool>>>>,
        tasks: Arc<std::sync::Mutex<std::collections::HashMap<String, TaskInfo>>>,
    ) {
        while let Ok((task_id, task_type)) = task_receiver.recv() {
            // 更新任务状态为运行中
            {
                let mut tasks_guard = tasks.lock().unwrap();
                if let Some(task) = tasks_guard.get_mut(&task_id) {
                    task.status = TaskStatus::Running;
                    task.started_at = Some(std::time::Instant::now());
                }
            }

            // 获取停止标志
            let stop_flag = {
                let flags = stop_flags.lock().unwrap();
                flags.get(&task_id).cloned()
            };

            // 执行任务
            let result = match task_type {
                TaskType::Scan { root_path, config } => {
                    Self::execute_scan_task(
                        &task_id,
                        &root_path,
                        config,
                        &result_sender,
                        stop_flag
                    )
                }
                TaskType::Delete { items } => {
                    Self::execute_delete_task(
                        &task_id,
                        items,
                        &result_sender,
                        stop_flag
                    )
                }
            };

            // 更新任务状态
            {
                let mut tasks_guard = tasks.lock().unwrap();
                if let Some(task) = tasks_guard.get_mut(&task_id) {
                    task.status = if result.is_ok() {
                        TaskStatus::Completed
                    } else {
                        TaskStatus::Failed
                    };
                    task.completed_at = Some(std::time::Instant::now());
                }
            }

            if let Err(e) = result {
                tracing::error!("任务执行失败 {}: {}", task_id, e);
            }
        }
    }

    /// 执行扫描任务
    fn execute_scan_task(
        task_id: &str,
        root_path: &PathBuf,
        config: ScannerConfig,
        result_sender: &Sender<(String, TaskResult)>,
        stop_flag: Option<Arc<AtomicBool>>,
    ) -> Result<(), AppError> {
        tracing::info!("开始执行扫描任务: {}", task_id);

        let scanner = DirectoryScanner::new(config);
        
        // 创建进度发送通道
        let (progress_sender, progress_receiver) = bounded(100);
        
        // 创建结果发送通道
        let (scan_result_sender, result_receiver) = bounded(100);

        // 启动进度监听线程
        let task_id_clone = task_id.to_string();
        let result_sender_clone = result_sender.clone();
        let progress_handle = thread::spawn(move || {
            while let Ok(progress) = progress_receiver.recv() {
                let result = TaskResult::ScanProgress(progress);
                if result_sender_clone.send((task_id_clone.clone(), result)).is_err() {
                    break;
                }
            }
        });
        
        // 启动单个结果监听线程
        let task_id_clone2 = task_id.to_string();
        let result_sender_clone2 = result_sender.clone();
        let scan_result_handle = thread::spawn(move || {
            while let Ok(scan_result) = result_receiver.recv() {
                let result = TaskResult::ScanResultFound(scan_result);
                if result_sender_clone2.send((task_id_clone2.clone(), result)).is_err() {
                    break;
                }
            }
        });

        // 执行扫描
        let scan_result = scanner.scan_directory(
            root_path,
            Some(progress_sender),
            Some(scan_result_sender), // 使用正确的 Sender<ScanResult>
            stop_flag
        );

        // 等待监听线程结束
        drop(progress_handle);
        drop(scan_result_handle);

        match scan_result {
            Ok(results) => {
                let task_result = TaskResult::ScanCompleted(results);
                result_sender.send((task_id.to_string(), task_result))
                    .map_err(|_| AppError::Scan {
                        message: "无法发送扫描结果".to_string(),
                    })?;
                
                tracing::info!("扫描任务完成: {}", task_id);
            }
            Err(e) => {
                let task_result = TaskResult::ScanError(e.to_string());
                result_sender.send((task_id.to_string(), task_result))
                    .map_err(|_| AppError::Scan {
                        message: "无法发送扫描错误".to_string(),
                    })?;
                
                return Err(e);
            }
        }

        Ok(())
    }

    /// 执行删除任务
    fn execute_delete_task(
        task_id: &str,
        items: Vec<ScanResult>,
        result_sender: &Sender<(String, TaskResult)>,
        stop_flag: Option<Arc<AtomicBool>>,
    ) -> Result<(), AppError> {
        tracing::info!("开始执行删除任务: {} (删除 {} 个项目)", task_id, items.len());

        let total = items.len();
        let completed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let success_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let deleted_ids = Arc::new(std::sync::Mutex::new(Vec::new()));

        // 并行删除
        items.par_iter().for_each(|item| {
            // 检查停止标志
            if let Some(ref stop_flag) = stop_flag {
                if stop_flag.load(Ordering::Relaxed) {
                    return;
                }
            }

            // 发送进度更新
            let current_completed = completed.fetch_add(1, Ordering::Relaxed) + 1;
            let progress_result = TaskResult::DeleteProgress {
                total,
                completed: current_completed,
                current_path: Some(item.path.clone()),
            };
            
            if result_sender.send((task_id.to_string(), progress_result)).is_err() {
                tracing::warn!("发送删除进度失败");
            }

            // 执行删除
            match safe_delete_directory(&item.path) {
                Ok(_) => {
                    success_count.fetch_add(1, Ordering::Relaxed);
                    let mut ids = deleted_ids.lock().unwrap();
                    ids.push(item.id.clone());
                    
                    tracing::info!("成功删除: {}", item.path.display());
                }
                Err(e) => {
                    tracing::error!("删除失败 {}: {}", item.path.display(), e);
                }
            }
        });

        let final_success = success_count.load(Ordering::Relaxed);
        let final_failed = total - final_success;
        let final_deleted_ids = {
            let ids = deleted_ids.lock().unwrap();
            ids.clone()
        };

        // 发送最终结果
        let final_result = TaskResult::DeleteCompleted {
            total,
            success: final_success,
            failed: final_failed,
            deleted_ids: final_deleted_ids,
        };

        result_sender.send((task_id.to_string(), final_result))
            .map_err(|_| AppError::Delete {
                message: "无法发送删除结果".to_string(),
            })?;

        tracing::info!(
            "删除任务完成: {} (成功: {}, 失败: {})", 
            task_id, final_success, final_failed
        );

        Ok(())
    }
}

impl Default for BackgroundTaskManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 任务管理器的辅助函数
impl BackgroundTaskManager {
    /// 检查是否有正在运行的扫描任务
    #[allow(dead_code)]
    pub fn has_running_scan(&self) -> bool {
        let tasks = self.tasks.lock().unwrap();
        tasks.values().any(|task| {
            matches!(task.status, TaskStatus::Running) && 
            matches!(task.task_type, TaskType::Scan { .. })
        })
    }

    /// 检查是否有正在运行的删除任务
    #[allow(dead_code)]
    pub fn has_running_delete(&self) -> bool {
        let tasks = self.tasks.lock().unwrap();
        tasks.values().any(|task| {
            matches!(task.status, TaskStatus::Running) && 
            matches!(task.task_type, TaskType::Delete { .. })
        })
    }

    /// 获取运行中的任务数量
    #[allow(dead_code)]
    pub fn running_task_count(&self) -> usize {
        let tasks = self.tasks.lock().unwrap();
        tasks.values().filter(|task| {
            matches!(task.status, TaskStatus::Running)
        }).count()
    }

    /// 取消所有运行中的任务
    pub fn cancel_all_running(&self) {
        let task_ids: Vec<_> = {
            let tasks = self.tasks.lock().unwrap();
            tasks.iter()
                .filter(|(_, task)| matches!(task.status, TaskStatus::Running))
                .map(|(id, _)| id.clone())
                .collect()
        };

        for task_id in task_ids {
            if let Err(e) = self.cancel_task(&task_id) {
                tracing::warn!("取消任务失败 {}: {}", task_id, e);
            }
        }
    }
}

// 实现 Drop trait 来优雅关闭
impl Drop for BackgroundTaskManager {
    fn drop(&mut self) {
        tracing::info!("正在关闭后台任务管理器...");
        self.cancel_all_running();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use crate::scanner::ScannerConfig;

    #[test]
    fn test_task_manager_creation() {
        let manager = BackgroundTaskManager::new();
        assert_eq!(manager.running_task_count(), 0);
        assert!(!manager.has_running_scan());
        assert!(!manager.has_running_delete());
    }

    #[test]
    fn test_scan_task_submission() {
        let manager = BackgroundTaskManager::new();
        let temp_dir = TempDir::new().unwrap();
        
        let task_id = manager.submit_scan_task(
            temp_dir.path().to_path_buf(),
            ScannerConfig::default()
        ).unwrap();

        assert!(!task_id.is_empty());
        
        // 任务应该在队列中
        let task_info = manager.get_task_info(&task_id).unwrap();
        assert_eq!(task_info.id, task_id);
        assert!(matches!(task_info.task_type, TaskType::Scan { .. }));
    }

    #[test]
    fn test_delete_task_submission() {
        let manager = BackgroundTaskManager::new();
        let items = vec![]; // 空的删除列表

        let task_id = manager.submit_delete_task(items).unwrap();
        assert!(!task_id.is_empty());

        let task_info = manager.get_task_info(&task_id).unwrap();
        assert_eq!(task_info.id, task_id);
        assert!(matches!(task_info.task_type, TaskType::Delete { .. }));
    }

    #[test]
    fn test_task_cancellation() {
        let manager = BackgroundTaskManager::new();
        let temp_dir = TempDir::new().unwrap();
        
        let task_id = manager.submit_scan_task(
            temp_dir.path().to_path_buf(),
            ScannerConfig::default()
        ).unwrap();

        // 取消任务
        manager.cancel_task(&task_id).unwrap();

        // 检查任务状态
        let task_info = manager.get_task_info(&task_id).unwrap();
        assert_eq!(task_info.status, TaskStatus::Cancelled);
    }

    #[test]
    fn test_task_cleanup() {
        let manager = BackgroundTaskManager::new();
        let temp_dir = TempDir::new().unwrap();
        
        // 提交并取消一个任务
        let task_id = manager.submit_scan_task(
            temp_dir.path().to_path_buf(),
            ScannerConfig::default()
        ).unwrap();
        manager.cancel_task(&task_id).unwrap();

        // 清理任务
        manager.cleanup_completed_tasks();

        // 任务应该被清理掉
        assert!(manager.get_task_info(&task_id).is_none());
    }

    #[test]
    fn test_task_info_duration() {
        let mut task_info = TaskInfo::new(
            "test".to_string(),
            TaskType::Delete { items: vec![] }
        );

        // 新任务没有持续时间
        assert!(task_info.duration().is_none());

        // 设置开始时间
        task_info.started_at = Some(std::time::Instant::now());
        let duration1 = task_info.duration().unwrap();

        // 稍等一下
        std::thread::sleep(std::time::Duration::from_millis(10));
        
        // 持续时间应该增加
        let duration2 = task_info.duration().unwrap();
        assert!(duration2 > duration1);

        // 设置完成时间
        task_info.completed_at = Some(std::time::Instant::now());
        let final_duration = task_info.duration().unwrap();
        
        // 完成后持续时间应该固定
        std::thread::sleep(std::time::Duration::from_millis(10));
        assert_eq!(task_info.duration().unwrap(), final_duration);
    }
}
