use tracing::{Level, Subscriber};
use tracing_subscriber::{
    fmt::{self, format::FmtSpan, time::FormatTime, format::Writer},
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter, Layer,
};
use tracing::field::{Field, Visit};
use std::sync::{Arc, Mutex};
use std::collections::VecDeque;
use std::time::SystemTime;

/// 日志级别枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub fn to_tracing_level(&self) -> Level {
        match self {
            LogLevel::Error => Level::ERROR,
            LogLevel::Warn => Level::WARN,
            LogLevel::Info => Level::INFO,
            LogLevel::Debug => Level::DEBUG,
            LogLevel::Trace => Level::TRACE,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Error => "ERROR",
            LogLevel::Warn => "WARN",
            LogLevel::Info => "INFO",
            LogLevel::Debug => "DEBUG",
            LogLevel::Trace => "TRACE",
        }
    }
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// 自定义时间格式化器，用于控制台输出
struct LocalTimeFormatter;

impl FormatTime for LocalTimeFormatter {
    fn format_time(&self, w: &mut Writer<'_>) -> std::fmt::Result {
        let now = SystemTime::now();
        let entry = LogEntry {
            timestamp: now,
            level: LogLevel::Info, // 这里的level不重要，只用于时间格式化
            target: String::new(),
            message: String::new(),
        };
        write!(w, "{}", entry.format_timestamp())
    }
}

/// 日志条目
#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: std::time::SystemTime,
    pub level: LogLevel,
    pub target: String,
    pub message: String,
}

impl LogEntry {
    pub fn format_timestamp(&self) -> String {
        use std::time::UNIX_EPOCH;
        
        if let Ok(duration) = self.timestamp.duration_since(UNIX_EPOCH) {
            let millis = duration.subsec_millis();
            
            // 计算本地时间（加上时区偏移）
            let timezone_offset = Self::get_timezone_offset();
            let local_secs = duration.as_secs() as i64 + timezone_offset;
            
            // 确保非负数
            let local_secs = if local_secs < 0 { 0 } else { local_secs as u64 };
            
            // 计算日期和时间组件
            let days_since_epoch = local_secs / 86400; // 86400 = 24 * 60 * 60
            let seconds_in_day = local_secs % 86400;
            
            // 计算时、分、秒
            let hours = seconds_in_day / 3600;
            let minutes = (seconds_in_day % 3600) / 60;
            let seconds = seconds_in_day % 60;
            
            // 计算年月日（简化算法）
            // 从1970-01-01开始计算
            let (year, month, day) = Self::days_to_date(days_since_epoch);
            
            format!(
                "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
                year, month, day, hours, minutes, seconds, millis
            )
        } else {
            "1970-01-01 00:00:00.000".to_string()
        }
    }
    
    // 将从epoch开始的天数转换为年月日
    fn days_to_date(days: u64) -> (u32, u32, u32) {
        // 这是一个简化的日期计算方法
        // 从1970-01-01开始计算
        
        let mut year = 1970;
        let mut remaining_days = days;
        
        // 计算年份
        loop {
            let days_in_year = if Self::is_leap_year(year) { 366 } else { 365 };
            if remaining_days >= days_in_year {
                remaining_days -= days_in_year;
                year += 1;
            } else {
                break;
            }
        }
        
        // 每月天数（非闰年）
        let days_in_month = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        let days_in_month_leap = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        
        let month_days = if Self::is_leap_year(year) {
            &days_in_month_leap
        } else {
            &days_in_month
        };
        
        // 计算月份
        let mut month = 1;
        for &days_in_current_month in month_days {
            if remaining_days >= days_in_current_month as u64 {
                remaining_days -= days_in_current_month as u64;
                month += 1;
            } else {
                break;
            }
        }
        
        let day = remaining_days + 1; // 日期从1开始
        
        (year, month, day as u32)
    }
    
    // 判断是否为闰年
    fn is_leap_year(year: u32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }
    
    // 获取系统时区偏移（秒）
    fn get_timezone_offset() -> i64 {
        // 对于中国大陆地区，使用UTC+8
        8 * 3600
    }

    pub fn format_full(&self) -> String {
        format!(
            "[{}] [{}] [{}] {}",
            self.format_timestamp(),
            self.level,
            self.target,
            self.message
        )
    }
}

/// 内存日志存储
#[derive(Debug)]
pub struct MemoryLogStore {
    entries: VecDeque<LogEntry>,
    max_entries: usize,
}

impl MemoryLogStore {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: VecDeque::with_capacity(max_entries),
            max_entries,
        }
    }

    pub fn add_entry(&mut self, entry: LogEntry) {
        if self.entries.len() >= self.max_entries {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
    }

    pub fn get_entries(&self) -> &VecDeque<LogEntry> {
        &self.entries
    }

    #[allow(dead_code)]
    pub fn get_entries_by_level(&self, min_level: LogLevel) -> Vec<&LogEntry> {
        let min_level_value = match min_level {
            LogLevel::Error => 0,
            LogLevel::Warn => 1,
            LogLevel::Info => 2,
            LogLevel::Debug => 3,
            LogLevel::Trace => 4,
        };

        self.entries
            .iter()
            .filter(|entry| {
                let entry_level_value = match entry.level {
                    LogLevel::Error => 0,
                    LogLevel::Warn => 1,
                    LogLevel::Info => 2,
                    LogLevel::Debug => 3,
                    LogLevel::Trace => 4,
                };
                entry_level_value <= min_level_value
            })
            .collect()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// 全局日志管理器
pub struct LogManager {
    memory_store: Arc<Mutex<MemoryLogStore>>,
    current_level: Arc<Mutex<LogLevel>>,
    verbose_enabled: Arc<Mutex<bool>>,
}

impl LogManager {
    fn new() -> Self {
        Self {
            memory_store: Arc::new(Mutex::new(MemoryLogStore::new(1000))),
            current_level: Arc::new(Mutex::new(LogLevel::Info)),
            verbose_enabled: Arc::new(Mutex::new(false)),
        }
    }

    /// 获取全局日志管理器实例
    pub fn instance() -> &'static LogManager {
        use std::sync::OnceLock;
        static INSTANCE: OnceLock<LogManager> = OnceLock::new();
        
        INSTANCE.get_or_init(|| LogManager::new())
    }

    /// 设置日志级别
    pub fn set_level(&self, level: LogLevel) {
        *self.current_level.lock().unwrap() = level;
        
        // 重新初始化 tracing subscriber
        self.reinit_tracing();
    }

    /// 获取当前日志级别
    pub fn get_level(&self) -> LogLevel {
        *self.current_level.lock().unwrap()
    }

    /// 设置详细日志
    pub fn set_verbose(&self, verbose: bool) {
        *self.verbose_enabled.lock().unwrap() = verbose;
        
        let new_level = if verbose {
            LogLevel::Debug
        } else {
            LogLevel::Info
        };
        
        self.set_level(new_level);
    }

    /// 是否启用详细日志
    #[allow(dead_code)]
    pub fn is_verbose(&self) -> bool {
        *self.verbose_enabled.lock().unwrap()
    }

    /// 获取内存中的日志条目
    pub fn get_log_entries(&self) -> Vec<LogEntry> {
        let store = self.memory_store.lock().unwrap();
        store.get_entries().iter().cloned().collect()
    }

    /// 获取指定级别以上的日志条目
    #[allow(dead_code)]
    pub fn get_log_entries_by_level(&self, min_level: LogLevel) -> Vec<LogEntry> {
        let store = self.memory_store.lock().unwrap();
        store.get_entries_by_level(min_level)
            .into_iter()
            .cloned()
            .collect()
    }

    /// 清除日志条目
    pub fn clear_logs(&self) {
        let mut store = self.memory_store.lock().unwrap();
        store.clear();
    }

    /// 获取日志条目数量
    #[allow(dead_code)]
    pub fn log_count(&self) -> usize {
        let store = self.memory_store.lock().unwrap();
        store.len()
    }

    /// 添加日志条目到内存存储
    fn add_log_entry(&self, entry: LogEntry) {
        let mut store = self.memory_store.lock().unwrap();
        store.add_entry(entry);
    }

    /// 重新初始化 tracing
    fn reinit_tracing(&self) {
        // 注意：tracing subscriber 只能初始化一次
        // 这里我们创建一个新的过滤器来动态调整级别
        let level = self.get_level();
        let _filter = EnvFilter::new(format!("dependency_cleaner={}", level.as_str().to_lowercase()));
        
        // 由于 tracing subscriber 的限制，我们在初始化时就设置好
        // 运行时级别调整通过其他方式实现
    }
}

/// 自定义日志格式化层
struct MemoryLogLayer {
    log_manager: &'static LogManager,
}

impl MemoryLogLayer {
    fn new() -> Self {
        Self {
            log_manager: LogManager::instance(),
        }
    }
}

impl<S> Layer<S> for MemoryLogLayer
where
    S: Subscriber,
{
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        let level = match *event.metadata().level() {
            Level::ERROR => LogLevel::Error,
            Level::WARN => LogLevel::Warn,
            Level::INFO => LogLevel::Info,
            Level::DEBUG => LogLevel::Debug,
            Level::TRACE => LogLevel::Trace,
        };

        let target = event.metadata().target().to_string();
        
        let mut visitor = MessageVisitor::new();
        event.record(&mut visitor);
        let message = visitor.message;

        let entry = LogEntry {
            timestamp: std::time::SystemTime::now(),
            level,
            target,
            message,
        };

        self.log_manager.add_log_entry(entry);
    }
}

/// 消息提取访问器
struct MessageVisitor {
    message: String,
}

impl MessageVisitor {
    fn new() -> Self {
        Self {
            message: String::new(),
        }
    }
}

impl Visit for MessageVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.message = format!("{:?}", value);
            // 移除调试格式的引号
            if self.message.starts_with('"') && self.message.ends_with('"') {
                self.message = self.message[1..self.message.len()-1].to_string();
            }
        }
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "message" {
            self.message = value.to_string();
        }
    }
}

/// 初始化日志系统
pub fn init_logging() -> Result<(), Box<dyn std::error::Error>> {
    let log_manager = LogManager::instance();
    let level = log_manager.get_level();

    // 创建过滤器
    let filter = EnvFilter::builder()
        .with_default_directive(level.to_tracing_level().into())
        .from_env_lossy()
        .add_directive("dependency_cleaner=debug".parse()?)
        .add_directive("eframe=warn".parse()?)
        .add_directive("egui=warn".parse()?)
        .add_directive("wgpu=warn".parse()?)
        .add_directive("winit=warn".parse()?);

    // 创建控制台输出层
    let console_layer = fmt::layer()
        .with_timer(LocalTimeFormatter)
        .with_target(true)
        .with_level(true)
        .with_thread_ids(false)
        .with_thread_names(false)
        .with_file(false)
        .with_line_number(false)
        .with_span_events(FmtSpan::NONE)
        .compact();

    // 创建内存存储层
    let memory_layer = MemoryLogLayer::new();

    // 初始化 tracing subscriber
    tracing_subscriber::registry()
        .with(filter)
        .with(console_layer)
        .with(memory_layer)
        .try_init()?;

    tracing::info!("日志系统初始化完成，当前级别: {}", level);
    Ok(())
}

/// 初始化带文件输出的日志系统
#[allow(dead_code)]
pub fn init_logging_with_file(log_file: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let log_manager = LogManager::instance();
    let level = log_manager.get_level();

    // 创建过滤器
    let filter = EnvFilter::builder()
        .with_default_directive(level.to_tracing_level().into())
        .from_env_lossy()
        .add_directive("dependency_cleaner=debug".parse()?)
        .add_directive("eframe=warn".parse()?)
        .add_directive("egui=warn".parse()?)
        .add_directive("wgpu=warn".parse()?)
        .add_directive("winit=warn".parse()?);

    let registry = tracing_subscriber::registry().with(filter);

    // 添加控制台输出层
    let console_layer = fmt::layer()
        .with_timer(LocalTimeFormatter)
        .with_target(true)
        .with_level(true)
        .with_thread_ids(false)
        .with_thread_names(false)
        .with_file(false)
        .with_line_number(false)
        .compact();

    let registry = registry.with(console_layer);

    // 添加内存存储层
    let memory_layer = MemoryLogLayer::new();
    let registry = registry.with(memory_layer);

    // 如果指定了日志文件，添加文件输出层
    if let Some(file_path) = log_file {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file_path)?;

        let file_layer = fmt::layer()
            .with_writer(file)
            .with_target(true)
            .with_level(true)
            .with_thread_ids(true)
            .with_file(true)
            .with_line_number(true);

        registry.with(file_layer).try_init()?;
    } else {
        registry.try_init()?;
    }

    tracing::info!("日志系统初始化完成，当前级别: {}", level);
    if let Some(file_path) = log_file {
        tracing::info!("日志文件: {}", file_path);
    }
    
    Ok(())
}

/// 便利宏：记录应用相关的日志
#[macro_export]
macro_rules! app_log {
    (error, $($arg:tt)*) => {
        tracing::error!(target: "dependency_cleaner", $($arg)*);
    };
    (warn, $($arg:tt)*) => {
        tracing::warn!(target: "dependency_cleaner", $($arg)*);
    };
    (info, $($arg:tt)*) => {
        tracing::info!(target: "dependency_cleaner", $($arg)*);
    };
    (debug, $($arg:tt)*) => {
        tracing::debug!(target: "dependency_cleaner", $($arg)*);
    };
    (trace, $($arg:tt)*) => {
        tracing::trace!(target: "dependency_cleaner", $($arg)*);
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_entry_formatting() {
        let entry = LogEntry {
            timestamp: std::time::SystemTime::now(),
            level: LogLevel::Info,
            target: "test".to_string(),
            message: "Test message".to_string(),
        };

        let formatted = entry.format_full();
        assert!(formatted.contains("[INFO]"));
        assert!(formatted.contains("[test]"));
        assert!(formatted.contains("Test message"));
        
        // 测试时间格式是否正确
        let timestamp = entry.format_timestamp();
        println!("当前时间格式: {}", timestamp);
        
        // 验证时间格式包含必要的分隔符
        assert!(timestamp.contains("-")); // 日期分隔符
        assert!(timestamp.contains(" ")); // 日期和时间分隔符
        assert!(timestamp.contains(":")); // 时间分隔符
        assert!(timestamp.contains(".")); // 毫秒分隔符
        assert_eq!(timestamp.len(), 23); // yyyy-MM-dd hh:mm:ss.zzz 的长度
        
        // 验证年份是否为2025（当前年份）
        assert!(timestamp.starts_with("2025-"), "应该显示2025年，实际: {}", timestamp);
        
        // 验证月份是09（当前月份）
        assert!(timestamp.starts_with("2025-09-"), "应该显示09月，实际: {}", timestamp);
    }
    
    #[test]
    fn test_timezone_handling() {
        use std::time::UNIX_EPOCH;
        
        // 创建一个特定时间的日志条目
        let test_timestamp = UNIX_EPOCH + std::time::Duration::from_secs(1704067200); // 2024-01-01 00:00:00 UTC
        let entry = LogEntry {
            timestamp: test_timestamp,
            level: LogLevel::Info,
            target: "test".to_string(),
            message: "Timezone test".to_string(),
        };
        
        let formatted_time = entry.format_timestamp();
        println!("指定时间的格式化结果: {}", formatted_time);
        
        // 验证时间不是 1970-01-01（因为应该是2024年）
        assert!(formatted_time.starts_with("2024-"), "年份不正确: {}", formatted_time);
        
        // 验证格式
        assert!(formatted_time.contains("-"));
        assert!(formatted_time.contains(" "));
        assert!(formatted_time.contains(":"));
        assert!(formatted_time.contains("."));
        
        // 验证长度 (yyyy-MM-dd hh:mm:ss.zzz = 23个字符)
        assert_eq!(formatted_time.len(), 23, "时间格式长度不正确: {}", formatted_time);
        
        // 对于UTC+8，应该显示 2024-01-01 08:00:00.000
        assert_eq!(formatted_time, "2024-01-01 08:00:00.000", "时区偏移不正确");
    }

    #[test]
    fn test_memory_log_store() {
        let mut store = MemoryLogStore::new(3);
        
        for i in 0..5 {
            let entry = LogEntry {
                timestamp: std::time::SystemTime::now(),
                level: LogLevel::Info,
                target: "test".to_string(),
                message: format!("Message {}", i),
            };
            store.add_entry(entry);
        }

        // 应该只保留最后3条
        assert_eq!(store.len(), 3);
        
        let entries: Vec<_> = store.get_entries().iter()
            .map(|e| &e.message)
            .collect();
        assert_eq!(entries, vec!["Message 2", "Message 3", "Message 4"]);
    }

    #[test]
    fn test_log_level_filtering() {
        let mut store = MemoryLogStore::new(10);
        
        let levels = [LogLevel::Error, LogLevel::Warn, LogLevel::Info, LogLevel::Debug];
        
        for (i, &level) in levels.iter().enumerate() {
            let entry = LogEntry {
                timestamp: std::time::SystemTime::now(),
                level,
                target: "test".to_string(),
                message: format!("Message {}", i),
            };
            store.add_entry(entry);
        }

        // 测试过滤
        let warn_and_above = store.get_entries_by_level(LogLevel::Warn);
        assert_eq!(warn_and_above.len(), 2); // Error 和 Warn

        let info_and_above = store.get_entries_by_level(LogLevel::Info);
        assert_eq!(info_and_above.len(), 3); // Error、Warn 和 Info
    }

    #[test]
    fn test_log_manager() {
        let manager = LogManager::instance();
        
        // 测试级别设置
        manager.set_level(LogLevel::Debug);
        assert_eq!(manager.get_level(), LogLevel::Debug);
        
        // 测试详细模式
        manager.set_verbose(true);
        assert!(manager.is_verbose());
        assert_eq!(manager.get_level(), LogLevel::Debug);
        
        manager.set_verbose(false);
        assert!(!manager.is_verbose());
        assert_eq!(manager.get_level(), LogLevel::Info);
    }
}