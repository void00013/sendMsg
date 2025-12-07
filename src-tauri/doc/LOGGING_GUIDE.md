# Tracing 日志系统使用指南

本项目已经封装了完整的日志系统，基于 Rust 的 `tracing` crate，提供了便捷的使用方式。

## 🚀 快速开始

### 1. 初始化日志系统

在应用程序启动时调用一次：

```rust
use wechatsendmsg_lib::logger;

fn main() {
    logger::init_logger();
    // 你的应用程序代码
}
```

### 2. 使用日志宏

我们提供了简洁的日志宏，自动包含模块路径信息：

```rust
use wechatsendmsg_lib::{log_info, log_warn, log_error, log_debug, log_trace};

fn my_function() {
    log_info!("这是一条信息日志");
    log_warn!("这是一条警告日志");
    log_error!("这是一条错误日志");
    log_debug!("这是一条调试日志");
    log_trace!("这是一条追踪日志");
}
```

## 📋 日志级别设置

### 环境变量设置

可以通过环境变量设置日志级别：

```bash
# Windows
set RUST_LOG=debug
cargo run

# Linux/Mac
export RUST_LOG=debug
cargo run
```

### 程序中动态设置

```rust
use wechatsendmsg_lib::logger;

logger::set_log_level("debug");
```

支持的日志级别：
- `trace` - 最详细的日志
- `debug` - 调试信息
- `info` - 一般信息（默认）
- `warn` - 警告信息
- `error` - 错误信息

## 🔍 高级功能

### 结构化日志

支持添加结构化数据到日志中：

```rust
log_info!(
    user_id = 12345,
    action = "login",
    duration_ms = 150,
    "用户登录成功"
);
```

### 函数调用跟踪

自动记录函数的进入和退出：

```rust
use wechatsendmsg_lib::log_function;

fn complex_function() {
    log_function!("complex_function");
    
    // 函数逻辑
    // 日志系统会自动记录函数进入和退出
}
```

### 错误处理

在错误处理中使用日志：

```rust
match some_risky_operation() {
    Ok(result) => {
        log_info!("操作成功，结果: {:?}", result);
    }
    Err(e) => {
        log_error!("操作失败: {}", e);
    }
}
```

## 🛠️ 集成示例

### 在 Tauri 命令中使用

```rust
#[tauri::command]
fn greet(name: &str) -> String {
    log_info!("收到问候请求，名称: {}", name);
    
    let response = format!("Hello, {}!", name);
    
    log_info!("返回问候响应: {}", response);
    response
}
```

### 在异步函数中使用

```rust
async fn async_operation() -> Result<String, String> {
    log_function!("async_operation");
    
    log_info!("开始异步操作");
    
    // 模拟异步工作
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    
    log_info!("异步操作完成");
    
    Ok("操作成功".to_string())
}
```

## 📊 最佳实践

### 1. 日志级别选择
- `trace` - 详细的程序执行流程，只在调试时使用
- `debug` - 调试信息，开发环境使用
- `info` - 重要的业务事件，生产环境默认级别
- `warn` - 需要注意但不会影响程序运行的问题
- `error` - 错误事件，可能影响程序功能

### 2. 日志内容规范
- 使用清晰的描述性消息
- 包含关键的业务数据
- 避免记录敏感信息（密码、密钥等）
- 使用结构化日志记录重要指标

### 3. 性能考虑
- 避免在高频循环中记录过多日志
- 使用适当的日志级别过滤
- 考虑异步日志记录对性能的影响

## 🔧 故障排除

### 日志不显示
1. 检查是否正确调用了 `init_logger()`
2. 检查日志级别设置是否正确
3. 确认环境变量 `RUST_LOG` 的设置

### 日志格式问题
日志系统使用默认的格式化输出，如果需要自定义格式，可以修改 `logger.rs` 中的配置。

## 📚 更多信息

- [Tracing 官方文档](https://docs.rs/tracing/)
- [Tracing Subscriber 文档](https://docs.rs/tracing-subscriber/)
- [Rust 日志最佳实践](https://rust-lang-nursery.github.io/rust-cookbook/development_tools/debugging/log.html)