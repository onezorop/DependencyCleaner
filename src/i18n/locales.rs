use std::collections::HashMap;
use super::Language;

/// 获取指定语言的翻译
pub fn get_translations(language: Language) -> HashMap<&'static str, &'static str> {
    match language {
        Language::English => get_english_translations(),
        Language::Chinese => get_chinese_translations(),
        Language::French => get_french_translations(),
        Language::Japanese => get_japanese_translations(),
        Language::German => get_german_translations(),
        Language::Spanish => get_spanish_translations(),
        Language::Italian => get_italian_translations(),
        Language::Russian => get_russian_translations(),
        Language::Korean => get_korean_translations(),
        Language::Portuguese => get_portuguese_translations(),
        Language::Arabic => get_arabic_translations(),
        Language::Dutch => get_dutch_translations(),
    }
}

/// 英文翻译
fn get_english_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    // UI基础文本
    map.insert("app_title", "Dependency Cleaner");
    map.insert("select_directory", "Select Root Directory");
    map.insert("scan", "Scan");
    map.insert("cancel", "Cancel");
    map.insert("scan_types", "Scan Types:");
    map.insert("no_scan_results", "No scan results");
    map.insert("delete_selected", "Delete Selected");
    map.insert("select_all", "Select All");
    map.insert("clear_selection", "Clear");
    map.insert("enable_verbose_logging", "Enable verbose logging");
    map.insert("logs", "Logs");
    map.insert("settings", "Settings");
    map.insert("about", "About");
    map.insert("quit", "Quit");
    map.insert("ready", "Ready");
    
    // 路径相关
    map.insert("please_select_directory", "Please select a directory to scan");
    map.insert("full_path", "Full path: {0}");
    
    // 表格标题
    map.insert("path", "Path");
    map.insert("type", "Type");
    map.insert("size", "Size");
    map.insert("file_count", "Files");
    
    // 状态文本
    map.insert("scan_idle", "Idle");
    map.insert("scan_scanning", "Scanning... ({0} paths scanned)");
    map.insert("scan_completed", "Completed ({0} found)");
    map.insert("scan_error", "Scan error: {0}");
    map.insert("delete_idle", "Idle");
    map.insert("delete_deleting", "Deleting... ({0}/{1})");
    map.insert("delete_deleting_with_path", "Deleting... ({0}/{1}) - {2}");
    map.insert("delete_completed", "Deleted (Success: {0}, Failed: {1}, Total: {2})");
    map.insert("delete_error", "Delete error: {0}");
    
    // 统计信息
    map.insert("total_stats", "{0} directories, {1}");
    map.insert("selected_stats", "Selected: {0} items, {1}");
    
    // 确认对话框
    map.insert("confirm_delete", "Confirm Delete");
    map.insert("confirm_delete_message", "About to delete {0} directories, total size {1}. Continue?");
    map.insert("confirm", "Confirm");
    map.insert("cancel_action", "Cancel");
    
    // 日志查看器
    map.insert("log_viewer", "Log Viewer");
    map.insert("log_entries", "Log entries: {0}");
    
    // 关于窗口
    map.insert("about_version", "Version: 0.1.0");
    map.insert("about_description", "A cross-platform, high-performance dependency cache scanner and cleaner");
    map.insert("about_supported_types", "Supported cache types:");
    map.insert("about_nodejs", "• Node.js (node_modules)");
    map.insert("about_cmake", "• CMake (build)");
    map.insert("about_rust", "• Rust (target)");
    map.insert("about_tech_stack", "Tech stack:");
    map.insert("about_rust_gui", "• Rust + egui + eframe");
    map.insert("about_rayon", "• rayon (parallel processing)");
    map.insert("about_walkdir", "• walkdir (directory traversal)");
    map.insert("about_tracing", "• tracing (logging system)");
    
    // 设置窗口
    map.insert("scan_settings", "Scan Settings");
    map.insert("max_scan_depth", "Max scan depth:");
    map.insert("thread_count", "Thread count:");
    map.insert("auto", "Auto");
    map.insert("log_settings", "Log Settings");
    map.insert("log_level", "Log level:");
    map.insert("cache_cleanup", "Cache Cleanup");
    map.insert("clear_app_logs", "Clear application logs");
    map.insert("language_settings", "Language Settings");
    map.insert("language", "Language:");
    
    map
}

/// 中文翻译
fn get_chinese_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    // UI基础文本
    map.insert("app_title", "依赖清理器");
    map.insert("select_directory", "选择根目录");
    map.insert("scan", "扫描");
    map.insert("cancel", "取消");
    map.insert("scan_types", "扫描类型:");
    map.insert("no_scan_results", "暂无扫描结果");
    map.insert("delete_selected", "删除选中项");
    map.insert("select_all", "全选");
    map.insert("clear_selection", "清除");
    map.insert("enable_verbose_logging", "启用详细日志");
    map.insert("logs", "日志");
    map.insert("settings", "设置");
    map.insert("about", "关于");
    map.insert("quit", "退出");
    map.insert("ready", "就绪");
    
    // 路径相关
    map.insert("please_select_directory", "请选择要扫描的根目录");
    map.insert("full_path", "完整路径: {0}");
    
    // 表格标题
    map.insert("path", "路径");
    map.insert("type", "类型");
    map.insert("size", "大小");
    map.insert("file_count", "文件数");
    
    // 状态文本
    map.insert("scan_idle", "空闲");
    map.insert("scan_scanning", "扫描中... (已扫描 {0} 个路径)");
    map.insert("scan_completed", "扫描完成 (共 {0} 个)");
    map.insert("scan_error", "扫描错误: {0}");
    map.insert("delete_idle", "空闲");
    map.insert("delete_deleting", "删除中... ({0}/{1})");
    map.insert("delete_deleting_with_path", "删除中... ({0}/{1}) - {2}");
    map.insert("delete_completed", "删除完成 (成功: {0}, 失败: {1}, 总计: {2})");
    map.insert("delete_error", "删除错误: {0}");
    
    // 统计信息
    map.insert("total_stats", "共 {0} 个目录, {1}");
    map.insert("selected_stats", "已选中: {0} 个, {1}");
    
    // 确认对话框
    map.insert("confirm_delete", "确认删除");
    map.insert("confirm_delete_message", "即将删除 {0} 个目录，总大小 {1}，是否继续？");
    map.insert("confirm", "确认删除");
    map.insert("cancel_action", "取消");
    
    // 日志查看器
    map.insert("log_viewer", "日志查看器");
    map.insert("log_entries", "日志条目: {0}");
    
    // 关于窗口
    map.insert("about_version", "版本: 0.1.0");
    map.insert("about_description", "一个跨平台、高并发、可扩展的本地依赖缓存扫描与清理工具");
    map.insert("about_supported_types", "支持的缓存类型：");
    map.insert("about_nodejs", "• Node.js (node_modules)");
    map.insert("about_cmake", "• CMake (build)");
    map.insert("about_rust", "• Rust (target)");
    map.insert("about_tech_stack", "技术栈：");
    map.insert("about_rust_gui", "• Rust + egui + eframe");
    map.insert("about_rayon", "• rayon (并行处理)");
    map.insert("about_walkdir", "• walkdir (目录遍历)");
    map.insert("about_tracing", "• tracing (日志系统)");
    
    // 设置窗口
    map.insert("scan_settings", "扫描设置");
    map.insert("max_scan_depth", "最大扫描深度:");
    map.insert("thread_count", "并行线程数:");
    map.insert("auto", "自动");
    map.insert("log_settings", "日志设置");
    map.insert("log_level", "日志级别:");
    map.insert("cache_cleanup", "缓存清理");
    map.insert("clear_app_logs", "清除应用日志");
    map.insert("language_settings", "语言设置");
    map.insert("language", "语言:");
    
    map
}

/// 法文翻译
fn get_french_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    // UI基础文本
    map.insert("app_title", "Nettoyeur de Dépendances");
    map.insert("select_directory", "Sélectionner le Répertoire");
    map.insert("scan", "Scanner");
    map.insert("cancel", "Annuler");
    map.insert("scan_types", "Types de scan:");
    map.insert("no_scan_results", "Aucun résultat de scan");
    map.insert("delete_selected", "Supprimer la Sélection");
    map.insert("select_all", "Tout Sélectionner");
    map.insert("clear_selection", "Effacer");
    map.insert("enable_verbose_logging", "Activer les journaux détaillés");
    map.insert("logs", "Journaux");
    map.insert("settings", "Paramètres");
    map.insert("about", "À Propos");
    map.insert("quit", "Quitter");
    map.insert("ready", "Prêt");
    
    // 路径相关
    map.insert("please_select_directory", "Veuillez sélectionner un répertoire à scanner");
    map.insert("full_path", "Chemin complet: {0}");
    
    // 表格标题
    map.insert("path", "Chemin");
    map.insert("type", "Type");
    map.insert("size", "Taille");
    map.insert("file_count", "Fichiers");
    
    // 状态文本
    map.insert("scan_idle", "Inactif");
    map.insert("scan_scanning", "Scan en cours... ({0} chemins scannés)");
    map.insert("scan_completed", "Terminé ({0} trouvés)");
    map.insert("scan_error", "Erreur de scan: {0}");
    map.insert("delete_idle", "Inactif");
    map.insert("delete_deleting", "Suppression... ({0}/{1})");
    map.insert("delete_deleting_with_path", "Suppression... ({0}/{1}) - {2}");
    map.insert("delete_completed", "Supprimé (Succès: {0}, Échec: {1}, Total: {2})");
    map.insert("delete_error", "Erreur de suppression: {0}");
    
    // 统计信息
    map.insert("total_stats", "{0} répertoires au total, {1}");
    map.insert("selected_stats", "Sélectionnés: {0} éléments, {1}");
    
    // 确认对话框
    map.insert("confirm_delete", "Confirmer la Suppression");
    map.insert("confirm_delete_message", "Sur le point de supprimer {0} répertoires, taille totale {1}. Continuer?");
    map.insert("confirm", "Confirmer");
    map.insert("cancel_action", "Annuler");
    
    // 日志查看器
    map.insert("log_viewer", "Visualiseur de Journaux");
    map.insert("log_entries", "Entrées de journal: {0}");
    
    // 关于窗口
    map.insert("about_version", "Version: 0.1.0");
    map.insert("about_description", "Un outil de nettoyage de cache de dépendances multiplateforme et haute performance");
    map.insert("about_supported_types", "Types de cache supportés:");
    map.insert("about_nodejs", "• Node.js (node_modules)");
    map.insert("about_cmake", "• CMake (build)");
    map.insert("about_rust", "• Rust (target)");
    map.insert("about_tech_stack", "Pile technologique:");
    map.insert("about_rust_gui", "• Rust + egui + eframe");
    map.insert("about_rayon", "• rayon (traitement parallèle)");
    map.insert("about_walkdir", "• walkdir (parcours de répertoire)");
    map.insert("about_tracing", "• tracing (système de journalisation)");
    
    // 设置窗口
    map.insert("scan_settings", "Paramètres de Scan");
    map.insert("max_scan_depth", "Profondeur maximale de scan:");
    map.insert("thread_count", "Nombre de threads:");
    map.insert("auto", "Automatique");
    map.insert("log_settings", "Paramètres de Journal");
    map.insert("log_level", "Niveau de journal:");
    map.insert("cache_cleanup", "Nettoyage du Cache");
    map.insert("clear_app_logs", "Effacer les journaux d'application");
    map.insert("language_settings", "Paramètres de Langue");
    map.insert("language", "Langue:");
    
    map
}

/// 日文翻译
fn get_japanese_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    // UI基础文本
    map.insert("app_title", "依存関係クリーナー");
    map.insert("select_directory", "ルートディレクトリを選択");
    map.insert("scan", "スキャン");
    map.insert("cancel", "キャンセル");
    map.insert("scan_types", "スキャンタイプ:");
    map.insert("no_scan_results", "スキャン結果がありません");
    map.insert("delete_selected", "選択項目を削除");
    map.insert("select_all", "すべて選択");
    map.insert("clear_selection", "クリア");
    map.insert("enable_verbose_logging", "詳細ログを有効にする");
    map.insert("logs", "ログ");
    map.insert("settings", "設定");
    map.insert("about", "について");
    map.insert("quit", "終了");
    map.insert("ready", "準備完了");
    
    // 路径相关
    map.insert("please_select_directory", "スキャンするディレクトリを選択してください");
    map.insert("full_path", "フルパス: {0}");
    
    // 表格标题
    map.insert("path", "パス");
    map.insert("type", "タイプ");
    map.insert("size", "サイズ");
    map.insert("file_count", "ファイル数");
    
    // 状态文本
    map.insert("scan_idle", "アイドル");
    map.insert("scan_scanning", "スキャン中... ({0} パススキャン済み)");
    map.insert("scan_completed", "完了 ({0} 個見つかりました)");
    map.insert("scan_error", "スキャンエラー: {0}");
    map.insert("delete_idle", "アイドル");
    map.insert("delete_deleting", "削除中... ({0}/{1})");
    map.insert("delete_deleting_with_path", "削除中... ({0}/{1}) - {2}");
    map.insert("delete_completed", "削除完了 (成功: {0}, 失敗: {1}, 合計: {2})");
    map.insert("delete_error", "削除エラー: {0}");
    
    // 统计信息
    map.insert("total_stats", "合計 {0} ディレクトリ, {1}");
    map.insert("selected_stats", "選択済み: {0} 個, {1}");
    
    // 确认对话框
    map.insert("confirm_delete", "削除の確認");
    map.insert("confirm_delete_message", "{0} 個のディレクトリを削除します。合計サイズ {1}。続行しますか？");
    map.insert("confirm", "削除を確認");
    map.insert("cancel_action", "キャンセル");
    
    // 日志查看器
    map.insert("log_viewer", "ログビューア");
    map.insert("log_entries", "ログエントリ: {0}");
    
    // 关于窗口
    map.insert("about_version", "バージョン: 0.1.0");
    map.insert("about_description", "クロスプラットフォーム、高性能な依存関係キャッシュスキャナー・クリーナー");
    map.insert("about_supported_types", "サポートされるキャッシュタイプ:");
    map.insert("about_nodejs", "• Node.js (node_modules)");
    map.insert("about_cmake", "• CMake (build)");
    map.insert("about_rust", "• Rust (target)");
    map.insert("about_tech_stack", "技術スタック:");
    map.insert("about_rust_gui", "• Rust + egui + eframe");
    map.insert("about_rayon", "• rayon (並列処理)");
    map.insert("about_walkdir", "• walkdir (ディレクトリトラバーサル)");
    map.insert("about_tracing", "• tracing (ログシステム)");
    
    // 设置窗口
    map.insert("scan_settings", "スキャン設定");
    map.insert("max_scan_depth", "最大スキャン深度:");
    map.insert("thread_count", "スレッド数:");
    map.insert("auto", "自動");
    map.insert("log_settings", "ログ設定");
    map.insert("log_level", "ログレベル:");
    map.insert("cache_cleanup", "キャッシュクリーンアップ");
    map.insert("clear_app_logs", "アプリケーションログをクリア");
    map.insert("language_settings", "言語設定");
    map.insert("language", "言語:");
    
    map
}

/// 德文翻译
fn get_german_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    map.insert("app_title", "Abhängigkeits-Reiniger");
    map.insert("select_directory", "Verzeichnis Auswählen");
    map.insert("scan", "Scannen");
    map.insert("cancel", "Abbrechen");
    map.insert("scan_types", "Scan-Typen:");
    map.insert("no_scan_results", "Keine Scan-Ergebnisse");
    map.insert("delete_selected", "Auswahl Löschen");
    map.insert("select_all", "Alle Auswählen");
    map.insert("clear_selection", "Löschen");
    map.insert("enable_verbose_logging", "Ausführliche Protokollierung aktivieren");
    map.insert("logs", "Protokolle");
    map.insert("settings", "Einstellungen");
    map.insert("about", "Über");
    map.insert("quit", "Beenden");
    map.insert("ready", "Bereit");
    
    // 路径相关
    map.insert("please_select_directory", "Bitte wählen Sie ein zu scannendes Verzeichnis aus");
    map.insert("full_path", "Vollständiger Pfad: {0}");
    
    // 表格标题
    map.insert("path", "Pfad");
    map.insert("type", "Typ");
    map.insert("size", "Größe");
    map.insert("file_count", "Dateien");
    
    // 状态文本
    map.insert("scan_idle", "Leerlauf");
    map.insert("scan_scanning", "Scannen... ({0} Pfade gescannt)");
    map.insert("scan_completed", "Abgeschlossen ({0} gefunden)");
    map.insert("scan_error", "Scan-Fehler: {0}");
    map.insert("delete_idle", "Leerlauf");
    map.insert("delete_deleting", "Löschen... ({0}/{1})");
    map.insert("delete_deleting_with_path", "Löschen... ({0}/{1}) - {2}");
    map.insert("delete_completed", "Gelöscht (Erfolgreich: {0}, Fehlgeschlagen: {1}, Gesamt: {2})");
    map.insert("delete_error", "Löschfehler: {0}");
    
    // 统计信息
    map.insert("total_stats", "{0} Verzeichnisse insgesamt, {1}");
    map.insert("selected_stats", "Ausgewählt: {0} Elemente, {1}");
    
    // 确认对话框
    map.insert("confirm_delete", "Löschen Bestätigen");
    map.insert("confirm_delete_message", "Dabei, {0} Verzeichnisse zu löschen, Gesamtgröße {1}. Fortfahren?");
    map.insert("confirm", "Bestätigen");
    map.insert("cancel_action", "Abbrechen");
    
    // 日志查看器
    map.insert("log_viewer", "Protokoll-Viewer");
    map.insert("log_entries", "Protokolleinträge: {0}");
    
    // 关于窗口
    map.insert("about_version", "Version: 0.1.0");
    map.insert("about_description", "Ein plattformübergreifender, hochleistungsfähiger Abhängigkeits-Cache-Scanner und -Reiniger");
    map.insert("about_supported_types", "Unterstützte Cache-Typen:");
    map.insert("about_nodejs", "• Node.js (node_modules)");
    map.insert("about_cmake", "• CMake (build)");
    map.insert("about_rust", "• Rust (target)");
    map.insert("about_tech_stack", "Technologie-Stack:");
    map.insert("about_rust_gui", "• Rust + egui + eframe");
    map.insert("about_rayon", "• rayon (parallele Verarbeitung)");
    map.insert("about_walkdir", "• walkdir (Verzeichnisdurchlauf)");
    map.insert("about_tracing", "• tracing (Protokollierungssystem)");
    
    // 设置窗口
    map.insert("scan_settings", "Scan-Einstellungen");
    map.insert("max_scan_depth", "Maximale Scan-Tiefe:");
    map.insert("thread_count", "Thread-Anzahl:");
    map.insert("auto", "Automatisch");
    map.insert("log_settings", "Protokoll-Einstellungen");
    map.insert("log_level", "Protokoll-Level:");
    map.insert("cache_cleanup", "Cache-Bereinigung");
    map.insert("clear_app_logs", "Anwendungsprotokolle löschen");
    map.insert("language_settings", "Spracheinstellungen");
    map.insert("language", "Sprache:");
    
    map
}

/// 西班牙文翻译
fn get_spanish_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    map.insert("app_title", "Limpiador de Dependencias");
    map.insert("select_directory", "Seleccionar Directorio");
    map.insert("scan", "Escanear");
    map.insert("cancel", "Cancelar");
    map.insert("scan_types", "Tipos de escaneo:");
    map.insert("no_scan_results", "Sin resultados de escaneo");
    map.insert("delete_selected", "Eliminar Seleccionados");
    map.insert("select_all", "Seleccionar Todo");
    map.insert("clear_selection", "Limpiar");
    map.insert("enable_verbose_logging", "Habilitar registro detallado");
    map.insert("logs", "Registros");
    map.insert("settings", "Configuración");
    map.insert("about", "Acerca de");
    map.insert("quit", "Salir");
    map.insert("ready", "Listo");
    
    // 路径相关
    map.insert("please_select_directory", "Por favor seleccione un directorio para escanear");
    map.insert("full_path", "Ruta completa: {0}");
    
    // 表格标题
    map.insert("path", "Ruta");
    map.insert("type", "Tipo");
    map.insert("size", "Tamaño");
    map.insert("file_count", "Archivos");
    
    // 状态文本
    map.insert("scan_idle", "Inactivo");
    map.insert("scan_scanning", "Escaneando... ({0} rutas escaneadas)");
    map.insert("scan_completed", "Completado ({0} encontrados)");
    map.insert("scan_error", "Error de escaneo: {0}");
    map.insert("delete_idle", "Inactivo");
    map.insert("delete_deleting", "Eliminando... ({0}/{1})");
    map.insert("delete_deleting_with_path", "Eliminando... ({0}/{1}) - {2}");
    map.insert("delete_completed", "Eliminado (Exitoso: {0}, Fallido: {1}, Total: {2})");
    map.insert("delete_error", "Error de eliminación: {0}");
    
    // 统计信息
    map.insert("total_stats", "{0} directorios en total, {1}");
    map.insert("selected_stats", "Seleccionados: {0} elementos, {1}");
    
    // 确认对话框
    map.insert("confirm_delete", "Confirmar Eliminación");
    map.insert("confirm_delete_message", "A punto de eliminar {0} directorios, tamaño total {1}. ¿Continuar?");
    map.insert("confirm", "Confirmar");
    map.insert("cancel_action", "Cancelar");
    
    // 日志查看器
    map.insert("log_viewer", "Visor de Registros");
    map.insert("log_entries", "Entradas de registro: {0}");
    
    // 关于窗口
    map.insert("about_version", "Versión: 0.1.0");
    map.insert("about_description", "Un escaneador y limpiador de caché de dependencias multiplataforma y de alto rendimiento");
    map.insert("about_supported_types", "Tipos de caché compatibles:");
    map.insert("about_nodejs", "• Node.js (node_modules)");
    map.insert("about_cmake", "• CMake (build)");
    map.insert("about_rust", "• Rust (target)");
    map.insert("about_tech_stack", "Pila tecnológica:");
    map.insert("about_rust_gui", "• Rust + egui + eframe");
    map.insert("about_rayon", "• rayon (procesamiento paralelo)");
    map.insert("about_walkdir", "• walkdir (recorrido de directorio)");
    map.insert("about_tracing", "• tracing (sistema de registro)");
    
    // 设置窗口
    map.insert("scan_settings", "Configuración de Escaneo");
    map.insert("max_scan_depth", "Profundidad máxima de escaneo:");
    map.insert("thread_count", "Número de hilos:");
    map.insert("auto", "Automático");
    map.insert("log_settings", "Configuración de Registro");
    map.insert("log_level", "Nivel de registro:");
    map.insert("cache_cleanup", "Limpieza de Caché");
    map.insert("clear_app_logs", "Limpiar registros de aplicación");
    map.insert("language_settings", "Configuración de Idioma");
    map.insert("language", "Idioma:");
    
    map
}

/// 意大利文翻译
fn get_italian_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    map.insert("app_title", "Pulitore Dipendenze");
    map.insert("select_directory", "Seleziona Directory");
    map.insert("scan", "Scansiona");
    map.insert("cancel", "Annulla");
    map.insert("scan_types", "Tipi di scansione:");
    map.insert("no_scan_results", "Nessun risultato di scansione");
    map.insert("delete_selected", "Elimina Selezionati");
    map.insert("select_all", "Seleziona Tutto");
    map.insert("clear_selection", "Cancella");
    map.insert("enable_verbose_logging", "Abilita logging dettagliato");
    map.insert("logs", "Log");
    map.insert("settings", "Impostazioni");
    map.insert("about", "Informazioni");
    map.insert("quit", "Esci");
    map.insert("ready", "Pronto");
    
    // 基本翻译，可以扩展
    map.insert("please_select_directory", "Seleziona una directory da scansionare");
    map.insert("full_path", "Percorso completo: {0}");
    map.insert("path", "Percorso");
    map.insert("type", "Tipo");
    map.insert("size", "Dimensione");
    map.insert("file_count", "File");
    map.insert("scan_idle", "Inattivo");
    map.insert("scan_scanning", "Scansione... ({0} percorsi scansionati)");
    map.insert("scan_completed", "Completato ({0} trovati)");
    map.insert("scan_error", "Errore di scansione: {0}");
    map.insert("language", "Lingua:");
    
    map
}

/// 俄文翻译
fn get_russian_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    map.insert("app_title", "Очиститель Зависимостей");
    map.insert("select_directory", "Выбрать Директорию");
    map.insert("scan", "Сканировать");
    map.insert("cancel", "Отмена");
    map.insert("scan_types", "Типы сканирования:");
    map.insert("no_scan_results", "Нет результатов сканирования");
    map.insert("delete_selected", "Удалить Выбранные");
    map.insert("select_all", "Выбрать Все");
    map.insert("clear_selection", "Очистить");
    map.insert("enable_verbose_logging", "Включить подробное логирование");
    map.insert("logs", "Логи");
    map.insert("settings", "Настройки");
    map.insert("about", "О программе");
    map.insert("quit", "Выход");
    map.insert("ready", "Готово");
    map.insert("language", "Язык:");
    map.insert("please_select_directory", "Пожалуйста, выберите директорию для сканирования");
    map.insert("path", "Путь");
    map.insert("type", "Тип");
    map.insert("size", "Размер");
    map.insert("file_count", "Файлы");
    
    map
}

/// 韩文翻译
fn get_korean_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    map.insert("app_title", "의존성 클리너");
    map.insert("select_directory", "디렉토리 선택");
    map.insert("scan", "스캔");
    map.insert("cancel", "취소");
    map.insert("scan_types", "스캔 유형:");
    map.insert("no_scan_results", "스캔 결과 없음");
    map.insert("delete_selected", "선택 항목 삭제");
    map.insert("select_all", "전체 선택");
    map.insert("clear_selection", "선택 해제");
    map.insert("enable_verbose_logging", "자세한 로깅 활성화");
    map.insert("logs", "로그");
    map.insert("settings", "설정");
    map.insert("about", "정보");
    map.insert("quit", "종료");
    map.insert("ready", "준비");
    map.insert("language", "언어:");
    map.insert("please_select_directory", "스캔할 디렉토리를 선택하세요");
    map.insert("path", "경로");
    map.insert("type", "유형");
    map.insert("size", "크기");
    map.insert("file_count", "파일");
    
    map
}

/// 葡萄牙文翻译
fn get_portuguese_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    map.insert("app_title", "Limpador de Dependências");
    map.insert("select_directory", "Selecionar Diretório");
    map.insert("scan", "Escanear");
    map.insert("cancel", "Cancelar");
    map.insert("scan_types", "Tipos de escaneamento:");
    map.insert("no_scan_results", "Sem resultados de escaneamento");
    map.insert("delete_selected", "Deletar Selecionados");
    map.insert("select_all", "Selecionar Tudo");
    map.insert("clear_selection", "Limpar");
    map.insert("enable_verbose_logging", "Ativar registro detalhado");
    map.insert("logs", "Registros");
    map.insert("settings", "Configurações");
    map.insert("about", "Sobre");
    map.insert("quit", "Sair");
    map.insert("ready", "Pronto");
    map.insert("language", "Idioma:");
    map.insert("please_select_directory", "Selecione um diretório para escanear");
    map.insert("path", "Caminho");
    map.insert("type", "Tipo");
    map.insert("size", "Tamanho");
    map.insert("file_count", "Arquivos");
    
    map
}

/// 阿拉伯文翻译
fn get_arabic_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    map.insert("app_title", "منظف التبعيات");
    map.insert("select_directory", "اختر المجلد");
    map.insert("scan", "فحص");
    map.insert("cancel", "إلغاء");
    map.insert("scan_types", "أنواع الفحص:");
    map.insert("no_scan_results", "لا توجد نتائج فحص");
    map.insert("delete_selected", "حذف المحدد");
    map.insert("select_all", "تحديد الكل");
    map.insert("clear_selection", "مسح");
    map.insert("enable_verbose_logging", "تفعيل السجل التفصيلي");
    map.insert("logs", "السجلات");
    map.insert("settings", "الإعدادات");
    map.insert("about", "حول");
    map.insert("quit", "خروج");
    map.insert("ready", "جاهز");
    map.insert("language", "اللغة:");
    map.insert("please_select_directory", "يرجى اختيار مجلد للفحص");
    map.insert("path", "المسار");
    map.insert("type", "النوع");
    map.insert("size", "الحجم");
    map.insert("file_count", "الملفات");
    
    map
}

/// 荷兰文翻译
fn get_dutch_translations() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    
    map.insert("app_title", "Afhankelijkheids Opschoner");
    map.insert("select_directory", "Selecteer Directory");
    map.insert("scan", "Scannen");
    map.insert("cancel", "Annuleren");
    map.insert("scan_types", "Scan types:");
    map.insert("no_scan_results", "Geen scan resultaten");
    map.insert("delete_selected", "Verwijder Geselecteerde");
    map.insert("select_all", "Alles Selecteren");
    map.insert("clear_selection", "Wissen");
    map.insert("enable_verbose_logging", "Uitgebreide logging inschakelen");
    map.insert("logs", "Logs");
    map.insert("settings", "Instellingen");
    map.insert("about", "Over");
    map.insert("quit", "Afsluiten");
    map.insert("ready", "Klaar");
    map.insert("language", "Taal:");
    map.insert("please_select_directory", "Selecteer een directory om te scannen");
    map.insert("path", "Pad");
    map.insert("type", "Type");
    map.insert("size", "Grootte");
    map.insert("file_count", "Bestanden");
    
    map
}