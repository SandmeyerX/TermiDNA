use std::fs;
use anyhow::{Context, Result};


pub fn get_powershell_history() -> Result<Vec<String>> {
    // 获取历史文件路径
    let output = std::process::Command::new("powershell")
        .args(["-Command", "(Get-PSReadlineOption).HistorySavePath"])
        .output()
        .context("执行PowerShell命令失败")?;

    if !output.status.success() {
        anyhow::bail!(
            "PowerShell错误: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let history_path = String::from_utf8_lossy(&output.stdout)
        .trim()
        .to_string();

    // 读取历史文件内容
    let content = fs::read_to_string(&history_path)
        .context(format!("无法读取历史文件: {}", history_path))?;

    Ok(content.lines().map(|s| s.to_string()).collect())
}
