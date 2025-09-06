use std::path::Path;

/// 缓存目录类型特征
pub trait CacheDirectoryType: Send + Sync {
    /// 获取类型名称
    fn name(&self) -> &str;
    
    /// 判断路径是否匹配此类型
    fn matches(&self, path: &Path) -> bool;
    
    /// 获取显示名称
    #[allow(dead_code)]
    fn display_name(&self) -> &str;
    
    /// 是否启用
    fn is_enabled(&self) -> bool;
    
    /// 设置启用状态
    fn set_enabled(&mut self, enabled: bool);
}

/// Node.js node_modules 目录
#[derive(Debug, Clone)]
pub struct NodeModulesType {
    enabled: bool,
}

impl NodeModulesType {
    pub fn new() -> Self {
        Self { enabled: true }
    }
}

impl Default for NodeModulesType {
    fn default() -> Self {
        Self::new()
    }
}

impl CacheDirectoryType for NodeModulesType {
    fn name(&self) -> &str {
        "node_modules"
    }
    
    fn matches(&self, path: &Path) -> bool {
        if !self.enabled {
            return false;
        }
        
        path.file_name()
            .and_then(|name| name.to_str())
            .map(|name| name == "node_modules")
            .unwrap_or(false)
    }
    
    fn display_name(&self) -> &str {
        "Node.js (node_modules)"
    }
    
    fn is_enabled(&self) -> bool {
        self.enabled
    }
    
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

/// CMake build 目录
#[derive(Debug, Clone)]
pub struct CMakeBuildType {
    enabled: bool,
}

impl CMakeBuildType {
    pub fn new() -> Self {
        Self { enabled: false }
    }
}

impl Default for CMakeBuildType {
    fn default() -> Self {
        Self::new()
    }
}

impl CacheDirectoryType for CMakeBuildType {
    fn name(&self) -> &str {
        "build"
    }
    
    fn matches(&self, path: &Path) -> bool {
        if !self.enabled {
            return false;
        }
        
        // 检查是否为 build 目录且包含 CMakeCache.txt 或 CMakeLists.txt
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name == "build" || name.starts_with("build-") {
                // 进一步检查是否确实是 CMake build 目录
                return path.join("CMakeCache.txt").exists() ||
                       path.parent().map_or(false, |p| p.join("CMakeLists.txt").exists());
            }
        }
        false
    }
    
    fn display_name(&self) -> &str {
        "CMake (build)"
    }
    
    fn is_enabled(&self) -> bool {
        self.enabled
    }
    
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

/// Rust target 目录
#[derive(Debug, Clone)]
pub struct RustTargetType {
    enabled: bool,
}

impl RustTargetType {
    pub fn new() -> Self {
        Self { enabled: false }
    }
}

impl Default for RustTargetType {
    fn default() -> Self {
        Self::new()
    }
}

impl CacheDirectoryType for RustTargetType {
    fn name(&self) -> &str {
        "target"
    }
    
    fn matches(&self, path: &Path) -> bool {
        if !self.enabled {
            return false;
        }
        
        // 检查是否为 target 目录且父目录包含 Cargo.toml
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name == "target" {
                // 检查是否确实是 Rust 项目的 target 目录
                return path.parent()
                    .map_or(false, |p| p.join("Cargo.toml").exists());
            }
        }
        false
    }
    
    fn display_name(&self) -> &str {
        "Rust (target)"
    }
    
    fn is_enabled(&self) -> bool {
        self.enabled
    }
    
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

/// 目录类型管理器
pub struct DirectoryTypeManager {
    types: Vec<Box<dyn CacheDirectoryType>>,
}

impl DirectoryTypeManager {
    pub fn new() -> Self {
        let types: Vec<Box<dyn CacheDirectoryType>> = vec![
            Box::new(NodeModulesType::new()),
            Box::new(CMakeBuildType::new()),
            Box::new(RustTargetType::new()),
        ];
        
        Self { types }
    }
    
    /// 获取所有类型
    #[allow(dead_code)]
    pub fn get_types(&self) -> &[Box<dyn CacheDirectoryType>] {
        &self.types
    }
    
    /// 获取可变类型引用
    #[allow(dead_code)]
    pub fn get_types_mut(&mut self) -> &mut [Box<dyn CacheDirectoryType>] {
        &mut self.types
    }
    
    /// 检查路径是否匹配任何启用的类型
    pub fn matches_any(&self, path: &Path) -> Option<&str> {
        for cache_type in &self.types {
            if cache_type.matches(path) {
                return Some(cache_type.name());
            }
        }
        None
    }
    
    /// 获取启用的类型列表
    #[allow(dead_code)]
    pub fn get_enabled_types(&self) -> Vec<&str> {
        self.types
            .iter()
            .filter(|t| t.is_enabled())
            .map(|t| t.name())
            .collect()
    }
    
    /// 设置类型启用状态
    #[allow(dead_code)]
    pub fn set_type_enabled(&mut self, type_name: &str, enabled: bool) {
        for cache_type in &mut self.types {
            if cache_type.name() == type_name {
                cache_type.set_enabled(enabled);
                break;
            }
        }
    }
    
    /// 获取类型的启用状态
    #[allow(dead_code)]
    pub fn is_type_enabled(&self, type_name: &str) -> bool {
        self.types
            .iter()
            .find(|t| t.name() == type_name)
            .map_or(false, |t| t.is_enabled())
    }
}

impl Default for DirectoryTypeManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_node_modules_matcher() {
        let node_modules = NodeModulesType::new();
        
        assert!(node_modules.matches(Path::new("/some/path/node_modules")));
        assert!(node_modules.matches(Path::new("node_modules")));
        assert!(!node_modules.matches(Path::new("/some/path/not_node_modules")));
        assert!(!node_modules.matches(Path::new("/some/path/node_modules_backup")));
    }

    #[test]
    fn test_cmake_build_matcher() {
        let temp_dir = TempDir::new().unwrap();
        let project_dir = temp_dir.path();
        let build_dir = project_dir.join("build");
        
        // 创建 CMakeLists.txt
        fs::write(project_dir.join("CMakeLists.txt"), "cmake_minimum_required(VERSION 3.10)").unwrap();
        fs::create_dir(&build_dir).unwrap();
        
        let cmake_build = CMakeBuildType::new();
        
        // 默认未启用
        assert!(!cmake_build.matches(&build_dir));
        
        // 启用后应该匹配
        let mut cmake_build = CMakeBuildType::new();
        cmake_build.set_enabled(true);
        assert!(cmake_build.matches(&build_dir));
    }

    #[test]
    fn test_rust_target_matcher() {
        let temp_dir = TempDir::new().unwrap();
        let project_dir = temp_dir.path();
        let target_dir = project_dir.join("target");
        
        // 创建 Cargo.toml
        fs::write(project_dir.join("Cargo.toml"), "[package]\nname = \"test\"").unwrap();
        fs::create_dir(&target_dir).unwrap();
        
        let rust_target = RustTargetType::new();
        
        // 默认未启用
        assert!(!rust_target.matches(&target_dir));
        
        // 启用后应该匹配
        let mut rust_target = RustTargetType::new();
        rust_target.set_enabled(true);
        assert!(rust_target.matches(&target_dir));
    }

    #[test]
    fn test_directory_type_manager() {
        let mut manager = DirectoryTypeManager::new();
        
        // 默认只有 node_modules 启用
        assert!(manager.is_type_enabled("node_modules"));
        assert!(!manager.is_type_enabled("build"));
        assert!(!manager.is_type_enabled("target"));
        
        // 启用 Rust target
        manager.set_type_enabled("target", true);
        assert!(manager.is_type_enabled("target"));
        
        // 检查启用的类型
        let enabled_types = manager.get_enabled_types();
        assert!(enabled_types.contains(&"node_modules"));
        assert!(enabled_types.contains(&"target"));
        assert!(!enabled_types.contains(&"build"));
    }
}