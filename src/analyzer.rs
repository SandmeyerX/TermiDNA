use rig::{
    completion::Prompt,
    providers::ollama,
    client::CompletionClient,
};
use anyhow::Result;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct CommandStats {
    top_commands: Vec<(String, usize)>,
    failed_commands: Vec<(String, usize)>,
    languages: std::collections::HashMap<String, usize>,
    tools: std::collections::HashMap<String, usize>,
    time_distribution: std::collections::HashMap<String, usize>,
    total: usize,
}

pub async fn analyze_command_stats(stats_json: &str) -> Result<String> {
    // 反序列化 JSON
    let stats: CommandStats = serde_json::from_str(stats_json)?;

    // 准备 prompt
    let system_prompt = r#"
You are a senior technical behavior analyst specializing in extracting developer personas 
from aggregated terminal command history statistics. 
You will be given JSON with aggregated stats (top commands, languages, tools, failed commands, 
time distribution). Your task: generate a concise, professional AND slightly entertaining persona report.
The report must contain:
1. **Identity Positioning** (developer archetype, e.g. "Rustacean hacker", "DevOps wizard")
2. **Skill Profile** (languages, tools, expertise areas inferred)
3. **Behavioral Traits** (work habits, e.g. night owl, tinkerer, perfectionist)
4. **Potential Weaknesses** (e.g. too many failed commands, lack of testing)
5. **Funny/entertaining nickname** (based on behavior)
"#;

    let prompt = format!("You must follow system rule. Here are the aggregated command stats:\n```json\n{}\n```", stats_json);

    // 调用 Ollama
    let client = ollama::Client::new()
        .agent("qwen3-coder:30b")
        .preamble(system_prompt)
        .build();
    let response = client
        .prompt(prompt)
        .await?;

    Ok(response)
}
