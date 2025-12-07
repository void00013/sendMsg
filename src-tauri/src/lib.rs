use std::io::Write;

pub mod logger;
pub mod demo;

use logger::init_logger;

/// 便捷的日志宏封装
/// 
/// 这些宏提供了更简洁的日志记录方式，自动包含模块路径和行号信息
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        tracing::info!($($arg)*)
    };
}

#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        tracing::error!($($arg)*)
    };
}

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        tracing::warn!($($arg)*)
    };
}

#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => {
        tracing::debug!($($arg)*)
    };
}

#[macro_export]
macro_rules! log_trace {
    ($($arg:tt)*) => {
        tracing::trace!($($arg)*)
    };
}

/// 记录函数进入和退出日志
/// 
/// # Examples
/// 
/// ```
/// use wechatsendmsg_lib::log_function;
/// 
/// fn my_function() {
///     log_function!("my_function");
///     // 函数逻辑
/// }
/// ```
#[macro_export]
macro_rules! log_function {
    ($func_name:expr) => {
        let _guard = $crate::logger::FunctionLogger::new($func_name);
    };
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    log_info!("收到问候请求，名称: {}", name);
    let response = format!("Hello, {}! You've been greeted from Rust!", name);
    log_info!("返回问候响应: {}", response);
    response
}

// 使用懒加载和互斥锁管理发送状态
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{channel, Sender};
use std::thread;

// 发送进度结构体
#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SendProgress {
    is_sending: bool,
    current_count: u64,
    total_count: u64,
    elapsed_time: u64,
}

// 发送状态共享变量
static mut SEND_THREAD: Option<thread::JoinHandle<()>> = None;
static mut STOP_SENDER: Option<Sender<()>> = None;
static mut PROGRESS: Option<Arc<Mutex<SendProgress>>> = None;

// 发送键盘事件的命令
#[tauri::command]
fn send_keys(message: &str, interval: u64, count: u64, duration: Option<u64>) {
    let total_count = if let Some(dur) = duration {
        // 如果提供了时长，使用一个很大的数作为总次数，实际由时长控制
        log_info!("开始发送消息: {}, 间隔: {}ms, 时长: {}ms", message, interval, dur);
        u64::MAX
    } else {
        log_info!("开始发送消息: {}, 间隔: {}ms, 次数: {}", message, interval, count);
        count
    };
    
    // 停止之前可能存在的发送线程
    unsafe {
        if let Some(sender) = STOP_SENDER.take() {
            let _ = sender.send(());
        }
        if let Some(thread) = SEND_THREAD.take() {
            let _ = thread.join();
        }
    }
    
    // 创建停止信号通道
    let (stop_tx, stop_rx) = channel();
    
    // 创建进度跟踪变量
    let progress = Arc::new(Mutex::new(SendProgress {
        is_sending: true,
        current_count: 0,
        total_count: if duration.is_some() { 0 } else { count }, // 时间模式下总次数为0表示由时长控制
        elapsed_time: 0,
    }));
    
    // 保存停止发送器和进度
    unsafe {
        STOP_SENDER = Some(stop_tx);
        PROGRESS = Some(progress.clone());
    }
    
    // 创建消息和参数的副本
    let message = message.to_string();
    
    // 启动新的发送线程
    let thread_handle = thread::spawn(move || {
        // 导入enigo库
        use enigo::*;
        
        // 创建enigo实例
        let mut enigo = match Enigo::new(&Settings::default()) {
            Ok(enigo) => enigo,
            Err(e) => {
                log_error!("创建enigo实例失败: {:?}", e);
                
                // 更新进度为发送失败
                if let Ok(mut p) = progress.lock() {
                    p.is_sending = false;
                }
                
                return;
            }
        };
        
        // 延迟一段时间，让用户有时间切换到目标窗口
        thread::sleep(std::time::Duration::from_millis(1000));
        
        // 记录开始时间
        let start_time = std::time::Instant::now();
        
        // 发送指定次数的消息
        for i in 0..total_count {
            // 检查是否收到停止信号
            if let Ok(()) = stop_rx.try_recv() {
                log_info!("收到停止信号，已停止发送");
                
                // 更新进度
                if let Ok(mut p) = progress.lock() {
                    p.is_sending = false;
                }
                
                return;
            }
            
            // 检查是否达到指定时长
            if let Some(dur) = duration {
                if start_time.elapsed().as_millis() >= dur.into() {
                    log_info!("达到指定发送时长，已停止发送");
                    
                    // 更新进度
                    if let Ok(mut p) = progress.lock() {
                        p.is_sending = false;
                    }
                    
                    return;
                }
            }
            
            log_info!("发送第 {} 条消息", i + 1);
            
            // 复制消息到剪贴板（根据不同操作系统选择不同的命令）
            let copy_success = if cfg!(target_os = "windows") {
                // Windows使用PowerShell
                std::process::Command::new("powershell.exe")
                    .args(["-Command", &format!("Set-Clipboard -Value '{}'", message.replace("'", "''"))])
                    .output()
                    .is_ok()
            } else if cfg!(target_os = "macos") {
                // macOS使用pbcopy
                match std::process::Command::new("pbcopy")
                    .stdin(std::process::Stdio::piped())
                    .spawn()
                {
                    Ok(mut child) => {
                        let write_result = child.stdin
                            .as_mut()
                            .map(|stdin| stdin.write_all(message.as_bytes()))
                            .transpose();
                        let wait_result = child.wait();
                        write_result.is_ok() && wait_result.is_ok()
                    }
                    Err(_) => {
                        log_error!("启动pbcopy失败");
                        false
                    }
                }
            } else {
                // 其他系统（如Linux）可以添加支持
                log_error!("不支持的操作系统");
                false
            };

            if !copy_success {
                log_error!("复制到剪贴板失败");
                continue;
            }
            
            // 模拟粘贴操作 (Ctrl+V)
            // 按下Ctrl键
            if let Err(e) = enigo.key(Key::Control, Direction::Press) {
                log_error!("按下Ctrl键失败: {:?}", e);
            }
            
            // 按下V键
            if let Err(e) = enigo.key(Key::V, Direction::Press) {
                log_error!("按下V键失败: {:?}", e);
            }
            
            // 释放Ctrl键
            if let Err(e) = enigo.key(Key::Control, Direction::Release) {
                log_error!("释放Ctrl键失败: {:?}", e);
            }
            
            // 模拟回车
            if let Err(e) = enigo.key(Key::Return, Direction::Press) {
                log_error!("按下回车键失败: {:?}", e);
            }
            
            // 更新进度
            if let Ok(mut p) = progress.lock() {
                p.current_count = i + 1;
                p.elapsed_time = start_time.elapsed().as_secs();
            }
            
            // 如果不是最后一条消息，等待指定间隔，期间检查停止信号
            if i < total_count - 1 {
                let mut waited = 0;
                while waited < interval {
                    // 检查是否收到停止信号
                    if let Ok(()) = stop_rx.try_recv() {
                        log_info!("收到停止信号，已停止发送");
                        
                        // 更新进度
                        if let Ok(mut p) = progress.lock() {
                            p.is_sending = false;
                        }
                        
                        return;
                    }
                    
                    // 检查是否达到指定时长
                    if let Some(dur) = duration {
                        if start_time.elapsed().as_millis() >= dur.into() {
                            log_info!("达到指定发送时长，已停止发送");
                            
                            // 更新进度
                            if let Ok(mut p) = progress.lock() {
                                p.is_sending = false;
                            }
                            
                            return;
                        }
                    }
                    
                    // 每次等待100ms检查一次
                    let wait_time = std::cmp::min(100, interval - waited);
                    thread::sleep(std::time::Duration::from_millis(wait_time));
                    waited += wait_time;
                }
            }
        }
        
        log_info!("消息发送完成");
        
        // 更新进度为发送完成
        if let Ok(mut p) = progress.lock() {
            p.is_sending = false;
            if duration.is_none() {
                p.current_count = count;
            }
            p.elapsed_time = start_time.elapsed().as_secs();
        }
    });
    
    // 保存线程句柄
    unsafe {
        SEND_THREAD = Some(thread_handle);
    }
}

// 停止发送命令
#[tauri::command]
fn stop_sending() {
    log_info!("收到停止发送命令");
    
    unsafe {
        // 发送停止信号
        if let Some(sender) = STOP_SENDER.take() {
            if let Err(e) = sender.send(()) {
                log_error!("发送停止信号失败: {:?}", e);
            }
        }
        
        // 等待发送线程结束
        if let Some(thread) = SEND_THREAD.take() {
            if let Err(e) = thread.join() {
                log_error!("等待发送线程结束失败: {:?}", e);
            }
        }
        // 重置进度
        PROGRESS = None;
    }
    
    log_info!("停止发送完成");
}

// 获取发送进度的命令
#[tauri::command]
fn get_send_progress() -> SendProgress {
    unsafe {
        if let Some(progress) = &PROGRESS {
            if let Ok(progress) = progress.lock() {
                return progress.clone();
            }
        }
    }
    
    // 默认返回未发送状态
    SendProgress {
        is_sending: false,
        current_count: 0,
        total_count: 0,
        elapsed_time: 0,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 初始化日志系统
    init_logger();
    
    log_info!("🎯 应用程序启动中...");
    
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, send_keys, stop_sending, get_send_progress])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
