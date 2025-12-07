use tracing::info;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use std::path::Path;
use std::fs;

/// 初始化日志系统
/// 
/// # Examples
/// 
/// ```
/// use wechatsendmsg_lib::logger::init_logger;
/// 
/// init_logger();
/// ```
pub fn init_logger() {
    let filter = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| "info".to_string());

    let env_filter = tracing_subscriber::EnvFilter::new(filter);
    
    // 检查是否为开发环境
    // Tauri会在开发模式下设置TAURI_ENVIRONMENT环境变量为"development"
    let is_dev = std::env::var("TAURI_ENVIRONMENT").unwrap_or_else(|_| "".to_string()) == "development";
    
    if is_dev {
        // 开发环境：只输出到控制台
        tracing_subscriber::registry()
            .with(env_filter)
            .with(tracing_subscriber::fmt::layer())
            .init();
    } else {
        // 生产环境：输出到控制台和文件
        // 尝试获取应用数据目录
        let app_data_dir = std::env::var("APPDATA")
            .or_else(|_| std::env::var("HOME").map(|home| format!("{}/Library/Application Support", home)))
            .unwrap_or_else(|_| ".".to_string());
        
        // 创建应用日志目录
        let app_name = "wechatsendmsg";
        let log_dir = Path::new(&app_data_dir)
            .join(app_name)
            .join("logs");
        
        // 创建日志目录
        if let Err(e) = fs::create_dir_all(&log_dir) {
            eprintln!("创建日志目录失败: {:?}", e);
            // 如果创建目录失败，只输出到控制台
            tracing_subscriber::registry()
                .with(env_filter)
                .with(tracing_subscriber::fmt::layer())
                .init();
        } else {
            // 设置文件滚动策略
            let file_appender = tracing_appender::rolling::daily(&log_dir, "app.log");
            let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
            
            // 初始化日志系统，同时输出到控制台和文件
            tracing_subscriber::registry()
                .with(env_filter)
                .with(tracing_subscriber::fmt::layer().with_writer(std::io::stdout))
                .with(tracing_subscriber::fmt::layer()
                    .with_writer(non_blocking)
                    .with_ansi(false)) // 文件输出不使用ANSI颜色
                .init();
        }
    }

    info!("🚀 日志系统初始化完成");
}

/// 设置日志级别
/// 
/// # Arguments
/// 
/// * `level` - 日志级别，支持 "trace", "debug", "info", "warn", "error"
/// 
/// # Examples
/// 
/// ```
/// use wechatsendmsg_lib::logger::set_log_level;
/// 
/// set_log_level("debug");
/// ```
pub fn set_log_level(level: &str) {
    let filter = match level.to_lowercase().as_str() {
        "trace" => tracing_subscriber::EnvFilter::new("trace"),
        "debug" => tracing_subscriber::EnvFilter::new("debug"),
        "info" => tracing_subscriber::EnvFilter::new("info"),
        "warn" => tracing_subscriber::EnvFilter::new("warn"),
        "error" => tracing_subscriber::EnvFilter::new("error"),
        _ => tracing_subscriber::EnvFilter::new("info"),
    };

    // 重新初始化日志系统
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("📊 日志级别已设置为: {}", level);
}

/// 函数日志记录器，用于自动记录函数进入和退出
pub struct FunctionLogger {
    name: &'static str,
}

impl FunctionLogger {
    pub fn new(name: &'static str) -> Self {
        tracing::info!("🔍 进入函数: {}", name);
        FunctionLogger { name }
    }
}

impl Drop for FunctionLogger {
    fn drop(&mut self) {
        tracing::info!("🏃 退出函数: {}", self.name);
    }
}