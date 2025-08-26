use chrono::{DateTime, Local};
use chrono::Timelike;
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize, Debug)]
pub struct CommandStats {
    top_commands: Vec<(String, usize)>, // 高频命令 Top N
    failed_commands: Vec<(String, usize)>, // 常见失败命令
    languages: HashMap<String, usize>,  // 语言工具统计
    tools: HashMap<String, usize>,      // 常用工具统计
    time_distribution: HashMap<String, usize>, // 时间段统计 (e.g. "00-06")
    total: usize,
}

pub fn aggregate_history(history: &[(String, DateTime<Local>)]) -> CommandStats {
    let mut counter: HashMap<String, usize> = HashMap::new();
    let mut failed: HashMap<String, usize> = HashMap::new();
    let mut languages: HashMap<String, usize> = HashMap::new();
    let mut tools: HashMap<String, usize> = HashMap::new();
    let mut time_distribution: HashMap<String, usize> = HashMap::new();

    let fail_pattern = Regex::new(r"(not found|command not recognized|error)").unwrap();

    for (cmd, ts) in history {
        // 提取主命令 (第一个词)
        let main_cmd = cmd.split_whitespace().next().unwrap_or("").to_string();
        *counter.entry(main_cmd.clone()).or_insert(0) += 1;

        // 失败命令检测
        if fail_pattern.is_match(cmd) {
            *failed.entry(main_cmd.clone()).or_insert(0) += 1;
        }

        // 语言工具分类
        match main_cmd.as_str() {
            "python" | "pip" => *languages.entry("Python".to_string()).or_insert(0) += 1,
            "node" | "npm" | "yarn" => *languages.entry("JavaScript/Node".to_string()).or_insert(0) += 1,
            "cargo" | "rustc" => *languages.entry("Rust".to_string()).or_insert(0) += 1,
            "go" => *languages.entry("Go".to_string()).or_insert(0) += 1,
            "javac" | "mvn" => *languages.entry("Java".to_string()).or_insert(0) += 1,
            _ => {}
        }

        // 常用工具
        match main_cmd.as_str() {
            "git" => *tools.entry("Git".to_string()).or_insert(0) += 1,
            "docker" | "docker-compose" => *tools.entry("Docker".to_string()).or_insert(0) += 1,
            "kubectl" => *tools.entry("Kubernetes".to_string()).or_insert(0) += 1,
            "vim" | "nvim" => *tools.entry("Vim".to_string()).or_insert(0) += 1,
            "code" => *tools.entry("VSCode".to_string()).or_insert(0) += 1,
            _ => {}
        }

        // 时间分布统计
        let hour = ts.hour();
        let slot = match hour {
            0..=5 => "00-06",
            6..=11 => "06-12",
            12..=17 => "12-18",
            18..=23 => "18-24",
            _ => "Unknown",
        };
        *time_distribution.entry(slot.to_string()).or_insert(0) += 1;
    }

    // Top N 排序
    let mut top_commands: Vec<_> = counter.into_iter().collect();
    top_commands.sort_by(|a, b| b.1.cmp(&a.1));
    let top_commands = top_commands.into_iter().take(10).collect();

    let mut failed_commands: Vec<_> = failed.into_iter().collect();
    failed_commands.sort_by(|a, b| b.1.cmp(&a.1));

    CommandStats {
        top_commands,
        failed_commands,
        languages,
        tools,
        time_distribution,
        total: history.len(),
    }
}
