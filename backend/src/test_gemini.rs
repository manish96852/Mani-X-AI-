use dotenvy::dotenv;
use rig::{client::ProviderClient, completion::Prompt, providers::gemini};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    
    let api_key = env::var("GEMINI_API_KEY").expect("GEMINI_API_KEY must be set in .env file");
    println!("🔑 Testing Gemini API Key: {}...", &api_key[..20]);
    
    let client = gemini::Client::from_env();
    
    let agent = client
        .agent("gemini-2.0-flash")
        .preamble("You are a helpful AI assistant for DeFi and cryptocurrency questions.")
        .temperature(0.7)
        .build();
    
    println!("📡 Sending test request to Gemini API...");
    
    let response = agent.prompt("Hello, this is a test. Respond with a brief greeting about being a DeFi AI assistant.").await?;
    
    println!("✅ Gemini API Response:");
    println!("{}", response);
    
    Ok(())
}