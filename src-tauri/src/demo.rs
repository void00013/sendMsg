//! 日志系统使用演示
//! 
//! 这个文件展示了如何在实际项目中使用日志系统

use crate::{logger, log_info, log_warn, log_error, log_debug, log_function};

/// 演示日志系统的基本使用
pub fn demo_basic_logging() {
    log_function!("demo_basic_logging");
    
    log_info!("这是一个信息日志");
    log_warn!("这是一个警告日志");
    log_error!("这是一个错误日志");
    log_debug!("这是一个调试日志");
}

/// 演示结构化日志的使用
pub fn demo_structured_logging() {
    log_function!("demo_structured_logging");
    
    let user_id = 12345;
    let action = "login";
    let duration_ms = 150;
    
    log_info!(
        user_id = user_id,
        action = action,
        duration_ms = duration_ms,
        "用户登录成功"
    );
    
    log_warn!(
        user_id = user_id,
        action = action,
        retry_count = 3,
        "登录重试次数过多"
    );
}

/// 演示错误处理与日志记录
pub fn demo_error_handling() {
    log_function!("demo_error_handling");
    
    match perform_operation("valid_input") {
        Ok(result) => {
            log_info!("操作成功，结果: {}", result);
        }
        Err(e) => {
            log_error!("操作失败: {}", e);
        }
    }
    
    match perform_operation("invalid_input") {
        Ok(result) => {
            log_info!("操作成功，结果: {}", result);
        }
        Err(e) => {
            log_error!("操作失败: {}", e);
        }
    }
}

/// 演示性能监控日志
pub fn demo_performance_logging() {
    log_function!("demo_performance_logging");
    
    let start = std::time::Instant::now();
    
    // 模拟一些工作
    std::thread::sleep(std::time::Duration::from_millis(100));
    
    let duration = start.elapsed();
    log_info!(
        operation = "demo_performance_logging",
        duration_ms = duration.as_millis(),
        "操作完成"
    );
}

/// 演示日志级别的动态调整
pub fn demo_log_level_adjustment() {
    log_function!("demo_log_level_adjustment");
    
    log_info!("当前日志级别演示");
    log_debug!("调试信息 - 可能不显示");
    
    // 设置调试级别
    logger::set_log_level("debug");
    log_debug!("现在调试信息应该显示了");
    
    // 设置错误级别
    logger::set_log_level("error");
    log_info!("这个信息应该不显示");
    log_error!("但错误信息应该显示");
}

/// 模拟一个可能失败的操作
fn perform_operation(input: &str) -> Result<String, String> {
    log_function!("perform_operation");
    
    if input == "invalid_input" {
        log_error!("收到无效输入: {}", input);
        return Err("输入参数无效".to_string());
    }
    
    log_info!("处理输入: {}", input);
    Ok(format!("处理结果: {}", input))
}

/// 运行所有演示
pub fn run_all_demos() {
    log_function!("run_all_demos");
    
    log_info!("开始日志系统演示");
    
    demo_basic_logging();
    demo_structured_logging();
    demo_error_handling();
    demo_performance_logging();
    demo_log_level_adjustment();
    
    log_info!("日志系统演示完成");
}