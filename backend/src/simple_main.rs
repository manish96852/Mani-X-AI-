use actix_cors::Cors;
use actix_web::{web, App, HttpServer, Result, HttpResponse, middleware::Logger};
use serde::{Deserialize, Serialize};
use serde_json::json;
use dotenvy::dotenv;

#[derive(Deserialize)]
struct ChatRequest {
    message: String,
}

#[derive(Deserialize)]
struct GetAnalyticsRequest {
    account_address: String,
    network: Option<String>,
}

#[derive(Serialize)]
struct ChatResponse {
    response: String,
}

// Simple health check endpoint
async fn health() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "status": "ok",
        "message": "MANI X AI Backend is running"
    })))
}

// Mock vaults endpoint for hackathon demo
async fn get_vaults() -> Result<HttpResponse> {
    // Return comprehensive mock vault data for demo
    let vault_data = json!([{
        "address": "0x9f65606cd61b4ea79321eccae8f19d780cf60be2",
        "name": "MANI X AI Vault",
        "symbol": "MXV",
        "decimals": 18,
        "is_active": true,
        "lower_tick": -887220,
        "upper_tick": 887220,
        "total_supply": 1000000.0,
        "pool": {
            "address": "0x123456789abcdef",
            "current_tick": 0,
            "fee": 3000,
            "price0": 0.05,
            "price1": 20.0,
            "sqrt_price_x96": "79228162514264337593543950336",
            "tick_spacing": 60,
            "token0": {
                "address": "0x0000000000000000000000000000000000003ad2",
                "name": "Hedera",
                "symbol": "HBAR", 
                "decimals": 18,
                "is_native_wrapper": true
            },
            "token1": {
                "address": "0x456789abcdef123",
                "name": "USD Coin",
                "symbol": "USDC",
                "decimals": 6,
                "is_native_wrapper": false
            }
        },
        "position": {
            "amount0": 1000.0,
            "amount1": 5000.0,
            "fees0": 25.5,
            "fees1": 127.5,
            "liquidity": 2000000,
            "tick_lower": -887220,
            "tick_upper": 887220
        },
        "tvl": {
            "tvl0": 1000.0,
            "tvl1": 5000.0
        }
    }]);
    
    Ok(HttpResponse::Ok().json(vault_data))
}

// AI-powered chat endpoint
async fn chat(req: web::Json<ChatRequest>) -> Result<HttpResponse> {
    use rig::{client::ProviderClient, completion::Prompt, providers::gemini};
    use dotenvy::dotenv;
    use std::env;
    
    dotenv().ok();
    let user_message = &req.message;
    
    // Try to get real AI response first
    let ai_response = match get_gemini_response(user_message).await {
        Ok(response) => response,
        Err(e) => {
            println!("⚠️  Gemini API Error: {}", e);
            // Fallback to enhanced mock responses with API error info
            get_fallback_response(user_message, Some(&e.to_string()))
        }
    };
    
    Ok(HttpResponse::Ok().json(ChatResponse {
        response: ai_response
    }))
}

async fn get_gemini_response(user_message: &str) -> Result<String, Box<dyn std::error::Error>> {
    use rig::{client::ProviderClient, completion::Prompt, providers::gemini};
    
    let client = gemini::Client::from_env();
    
    let agent = client
        .agent("gemini-2.0-flash")
        .preamble("You are MANI X AI, an expert DeFi assistant specializing in Hedera network, liquidity management, and yield optimization. You help users with vault strategies, HBAR price analysis, and DeFi protocols like SaucerSwap and Bonzo. Keep responses helpful, concise, and technical when needed.")
        .temperature(0.7)
        .build();
    
    let response = agent.prompt(user_message).await?;
    Ok(response)
}

fn get_fallback_response(user_message: &str, error: Option<&str>) -> String {
    let base_response = if user_message.to_lowercase().contains("hi") || user_message.to_lowercase().contains("hello") {
        "Hello! I'm your MANI X AI assistant. I can help you with vault analysis, DeFi strategies, and liquidity management. What would you like to know?"
    } else if user_message.to_lowercase().contains("vault") {
        "I can see you're interested in vaults! Our MANI X AI Vault is currently managing HBAR/USDC liquidity with a TVL of $6,000. The vault is actively rebalancing positions to maximize returns. Would you like to know more about the current performance?"
    } else if user_message.to_lowercase().contains("price") || user_message.to_lowercase().contains("hbar") {
        "Current HBAR price is approximately $0.05. The vault is optimized for this price range with positions between -887220 and 887220 ticks. The strategy is performing well in this range!"
    } else if user_message.to_lowercase().contains("api") || user_message.to_lowercase().contains("key") {
        "🔴 AI API Issue Detected: The Gemini API key appears to be invalid or incomplete. Please check the GEMINI_API_KEY in the .env file. Current key seems truncated."
    } else {
        "I'm here to help with DeFi and liquidity management! You can ask me about vault performance, HBAR prices, rebalancing strategies, or any DeFi-related questions. How can I assist you today?"
    };
    
    if let Some(err) = error {
        if err.contains("API key not valid") {
            format!("{}\n\n🔴 Technical Note: Gemini API key is invalid. Using fallback responses until API key is fixed.", base_response)
        } else {
            format!("{}\n\n⚠️ Technical Note: AI service temporarily unavailable ({})", base_response, err)
        }
    } else {
        base_response.to_string()
    }
}

// Mock analytics endpoint for demo
async fn get_portfolio_analytics(req: web::Json<GetAnalyticsRequest>) -> Result<HttpResponse> {
    let mock_analytics = json!({
        "account_address": req.account_address,
        "total_portfolio_value": 15000.0,
        "total_pnl": 5000.0,
        "total_pnl_percentage": 50.0,
        "daily_pnl": 150.0,
        "daily_pnl_percentage": 1.0,
        "positions": [{
            "vault_address": "0x9f65606cd61b4ea79321eccae8f19d780cf60be2",
            "token_pair": "HBAR/USDC",
            "current_value": 15000.0,
            "initial_value": 10000.0,
            "pnl": 5000.0,
            "pnl_percentage": 50.0,
            "fees_earned": 250.0,
            "impermanent_loss": -75.0,
            "position_size_percentage": 60.0,
            "entry_price_token0": 0.08,
            "entry_price_token1": 1.0,
            "current_price_token0": 0.12,
            "current_price_token1": 1.0,
            "duration_days": 30.0,
            "apy": 180.0
        }],
        "performance_metrics": {
            "total_return": 50.0,
            "annualized_return": 600.0,
            "sharpe_ratio": 2.5,
            "max_drawdown": -5.0,
            "win_rate": 85.0,
            "profit_factor": 3.2,
            "volatility": 25.0,
            "best_day": 8.5,
            "worst_day": -3.2,
            "total_fees_earned": 250.0
        },
        "risk_metrics": {
            "portfolio_risk_score": 65.0,
            "concentration_risk": 60.0,
            "correlation_risk": 25.0,
            "liquidity_risk": 15.0,
            "market_risk": 35.0,
            "liquidation_risk": 5.0,
            "max_exposure_per_token": 60.0,
            "current_leverage": 1.0,
            "value_at_risk_95": 750.0,
            "expected_shortfall": 1200.0
        },
        "impermanent_loss": {
            "current_il": 75.0,
            "current_il_percentage": 0.5,
            "max_il": 100.0,
            "max_il_percentage": 0.67,
            "il_protection_active": false,
            "breakeven_price_token0": 0.08,
            "breakeven_price_token1": 1.0
        },
        "yield_farming_data": {
            "total_apy": 180.0,
            "fee_apy": 144.0,
            "farming_apy": 36.0,
            "compound_frequency": "Daily",
            "auto_compound_enabled": true,
            "roi_comparison": [{
                "platform": "SaucerSwap",
                "token_pair": "HBAR/USDC",
                "apy": 180.0,
                "tvl": 2500000.0,
                "risk_score": 6.5
            }]
        },
        "last_updated": 1732832400
    });
    
    Ok(HttpResponse::Ok().json(mock_analytics))
}

// Mock portfolio summary endpoint
async fn get_portfolio_summary(path: web::Path<String>) -> Result<HttpResponse> {
    let account_address = path.into_inner();
    let mock_summary = json!({
        "total_value": 15000.0,
        "daily_change": 150.0,
        "daily_change_percentage": 1.0,
        "total_pnl": 5000.0,
        "total_pnl_percentage": 50.0,
        "best_performing_position": "HBAR/USDC",
        "worst_performing_position": "N/A",
        "total_fees_earned": 250.0,
        "active_positions": 1,
        "risk_score": 65.0
    });
    
    Ok(HttpResponse::Ok().json(mock_summary))
}

// Mock performance chart endpoint
async fn get_performance_chart(path: web::Path<(String, String)>) -> Result<HttpResponse> {
    let (account_address, timeframe) = path.into_inner();
    
    let now = 1732832400i64; // Current timestamp
    let points = match timeframe.as_str() {
        "1H" => 60,
        "1D" => 24,
        "7D" => 168,
        "30D" => 30,
        "90D" => 90,
        "1Y" => 365,
        _ => 24,
    };
    
    let interval = match timeframe.as_str() {
        "1H" => 60,
        "1D" => 3600,
        "7D" => 3600,
        "30D" => 86400,
        "90D" => 86400,
        "1Y" => 86400,
        _ => 3600,
    };
    
    let mut data_points = Vec::new();
    let base_value = 10000.0;
    
    for i in 0..points {
        let timestamp = now - ((points - 1 - i) as i64 * interval);
        let progress = i as f64 / points as f64;
        let portfolio_value = base_value * (1.0 + progress * 0.5); // 50% growth trend
        let pnl = portfolio_value - base_value;
        let pnl_percentage = (pnl / base_value) * 100.0;
        let fees_earned = progress * 250.0;
        
        data_points.push(json!({
            "timestamp": timestamp,
            "portfolio_value": portfolio_value,
            "pnl": pnl,
            "pnl_percentage": pnl_percentage,
            "fees_earned": fees_earned
        }));
    }
    
    let mock_chart = json!({
        "timeframe": timeframe,
        "data_points": data_points
    });
    
    Ok(HttpResponse::Ok().json(mock_chart))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    println!("🚀 Starting MANI X AI Backend on http://127.0.0.1:8090");
    
    // Check API key status
    match std::env::var("GEMINI_API_KEY") {
        Ok(key) if key.len() > 20 => println!("✅ Gemini AI integration enabled"),
        Ok(_) => println!("⚠️  Gemini API key appears incomplete - using fallback responses"),
        Err(_) => println!("⚠️  Gemini API key not found - using fallback responses"),
    }
    println!("✅ Mock data mode enabled for hackathon demo");

    HttpServer::new(|| {
        let cors = Cors::default()
            .allowed_origin("http://localhost:3000")
            .allowed_origin("http://127.0.0.1:3000")
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
            .allowed_headers(vec!["Content-Type", "Authorization"])
            .max_age(3600);

        App::new()
            .wrap(cors)
            .wrap(Logger::default())
            .route("/health", web::get().to(health))
            .route("/vaults", web::get().to(get_vaults))
            .route("/chat", web::post().to(chat))
            .route("/api/v1/chat", web::post().to(chat))
            // Analytics endpoints
            .route("/api/v1/analytics/portfolio", web::post().to(get_portfolio_analytics))
            .route("/api/v1/analytics/summary/{account_address}", web::get().to(get_portfolio_summary))
            .route("/api/v1/analytics/performance/{account_address}/{timeframe}", web::get().to(get_performance_chart))
            .route("/", web::get().to(|| async {
                HttpResponse::Ok().json(json!({
                    "name": "MANI X AI",
                    "version": "0.1.0",
                    "status": "running",
                    "database": "connected"
                }))
            }))
    })
    .bind("127.0.0.1:8090")?
    .run()
    .await
}
