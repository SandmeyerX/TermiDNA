mod aggregate;
mod analyzer;
mod pick_up;
mod translate;

use std::process::exit;

use crate::aggregate::aggregate_history;
use crate::analyzer::analyze_command_stats;
use crate::pick_up::get_powershell_history;
use crate::translate::{TranslateContext, translate_by_gpt_oss_20b};


#[tokio::main]
async fn main() {
    println!("🥰 正在获取PowerShell历史记录...");
    let history = get_powershell_history()
        .unwrap_or_else(|e| {
            println!("❌ 获取历史记录失败: {}", e);
            exit(1);
        });
    println!("✅ 成功获取 {} 条历史记录", history.len());
    println!("🤖 正在分析历史记录...");
    let state = aggregate_history(&history.iter().map(|cmd| (cmd.clone(), chrono::Local::now())).collect::<Vec<_>>());
    let stats_json = serde_json::to_string_pretty(&state)
        .expect("序列化统计数据失败");
    let analysis = analyze_command_stats(&stats_json)
        .await
        .unwrap_or_else(|e| {
            println!("❌ 分析失败: {}", e);
            exit(1)
        });
    println!("✅ 分析完成:\n\n{}", analysis);
    println!("🌐 正在翻译为中文...");
    let translate_ctx = TranslateContext {
        src_lang: "English".to_string(),
        tgt_lang: "Chinese".to_string(),
        text: analysis,
    };
    let translated = translate_by_gpt_oss_20b(&translate_ctx)
        .await;
    println!("✅ 翻译完成:\n\n{}", translated);
    println!("🎉 全部完成!");

}
