use rig::{
    providers::ollama,
    completion::Prompt, 
    client::CompletionClient, 
};

pub struct TranslateContext {
    pub src_lang: String,
    pub tgt_lang: String,
    pub text: String,
}

pub async fn translate_by_gpt_oss_20b(ctx: &TranslateContext) -> String {
    let client = ollama::Client::new();
    let friday = client.agent("gpt-oss:20b")
        .preamble("You are a professional AI translator. Your job is to translate text accurately and naturally. Just provide the translation without any explanations.")
        .build();
    
    let translate_prompt = format!(
        "Translate the following text from {} to {}: {}",
        ctx.src_lang, ctx.tgt_lang, ctx.text
    );
    
    let resp = friday.prompt(translate_prompt)
        .await
        .unwrap_or_else(|_| "Translation failed".to_string());
    
    // 清理输出中的思考内容
    resp
}
