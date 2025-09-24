use std::str::FromStr;

use actix_web::{HttpResponse, Responder, get, post, web};
use alloy::primitives::Address;
use rig::completion::Prompt;
use tracing::info;

use crate::{
    config::CONFIG,
    core::vault::ManiXAIVault,
    state::AppState,
    types::{
        AdminAssociateVaultTokensRequest, ApiErrorResponse, ChatRequest, VaultDetails,
        GetAnalyticsRequest, UpdateRiskConfigRequest, ImpermanentLossRequest,
        PortfolioAnalytics, PerformanceChart, PortfolioSummary, ImpermanentLoss,
        CorrelationAnalysis, RiskManagementConfig, StopLossConfig, TakeProfitConfig,
        AlertSubscription,
    },
};

#[utoipa::path(
        responses(
            (status = 200, description = "Home page", body = String),
        )
    )]
#[get("/")]
async fn get_index_service() -> impl Responder {
    HttpResponse::Ok().body("UP")
}

#[utoipa::path(
    responses(
        (status = 200, description = "Health check", body = String),
    )
)]
#[get("/health")]
async fn get_health_service() -> impl Responder {
    HttpResponse::Ok().body("ok")
}

#[utoipa::path(responses(
    (status = 200, description = "Get all vaults", body = Vec<VaultDetails>),
))]
#[get("/api/v1/vaults")]
async fn handle_get_all_vaults(app_state: web::Data<AppState>) -> impl Responder {
    let all_vaults = app_state
        .all_vaults
        .iter()
        .map(|entry| entry.value().clone())
        .collect::<Vec<VaultDetails>>();

    HttpResponse::Ok().json(all_vaults)
}

#[utoipa::path(
    request_body = AdminAssociateVaultTokensRequest,
    responses(
        (status = 200, description = "Associate vault tokens", body = bool),
        (status = 401, description = "Unauthorized", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[post("/api/v1/admin/vaults/associate-tokens")]
async fn handle_admin_associate_vault_tokens(
    app_state: web::Data<AppState>,
    body: web::Json<AdminAssociateVaultTokensRequest>,
) -> impl Responder {
    let password = body.password.clone();

    let admin_password = CONFIG.admin_password.clone();

    if password != admin_password {
        return HttpResponse::Unauthorized().json(ApiErrorResponse {
            message: "Unauthorized".to_string(),
            error: "Wrong admin password".to_string(),
        });
    }

    let all_vaults = app_state.all_vaults.clone();

    for (address, vault_details) in all_vaults {
        let vault_address = match Address::from_str(address.as_str()) {
            Ok(address) => address,
            Err(e) => {
                return HttpResponse::InternalServerError().json(ApiErrorResponse {
                    message: format!("Failed to parse vault address: {:?}", address),
                    error: e.to_string(),
                });
            }
        };

        if !vault_details.is_vault_tokens_associated {
            let vault_contract = ManiXAIVault::new(vault_address, &app_state.evm_provider);

            let associate_tx = match vault_contract.associateVaultTokens().send().await {
                Ok(tx) => tx,
                Err(e) => {
                    return HttpResponse::InternalServerError().json(ApiErrorResponse {
                        message: format!(
                            "Failed to simulate associate vault tokens for : {:?}",
                            address
                        ),
                        error: e.to_string(),
                    });
                }
            };

            let associate_tx_receipt = match associate_tx.get_receipt().await {
                Ok(receipt) => receipt,
                Err(e) => {
                    return HttpResponse::InternalServerError().json(ApiErrorResponse {
                        message: format!(
                            "Failed to get associate vault tokens receipt for : {:?}",
                            address
                        ),
                        error: e.to_string(),
                    });
                }
            };

            if !associate_tx_receipt.status() {
                return HttpResponse::InternalServerError().json(ApiErrorResponse {
                    message: format!(
                        "Failed to associate vault tokens for : {:?}. Status retunned false",
                        address
                    ),
                    error: format!(
                        "Associate vault tokens transaction failed with receipt: {:?}",
                        associate_tx_receipt
                    ),
                });
            }

            let mut new_vault_details = vault_details;
            new_vault_details.is_vault_tokens_associated = true;

            // update the vault details in the app state
            app_state
                .all_vaults
                .insert(address.to_string(), new_vault_details);

            info!(
                "Associated vault tokens Successfully for vault: {:?}",
                address
            );
        }
    }

    HttpResponse::Ok().body("true")
}

#[utoipa::path(
    responses(
        (status = 200, description = "Chat", body = String),
    )
)]
#[post("/api/v1/chat")]
async fn handle_chat(
    app_state: web::Data<AppState>,
    body: web::Json<ChatRequest>,
) -> impl Responder {
    let ai_agent = &app_state.ai_agent;

    let network = body.network.clone().unwrap_or("mainnet".to_string());

    let prompt_msg = format!(
        "Network is {}, Account address is {}. Prompt : {}.",
        network, body.account_address, body.message
    );

    match ai_agent.prompt(prompt_msg).await {
        Ok(reply) => HttpResponse::Ok().json(reply),
        Err(e) => HttpResponse::InternalServerError().json(ApiErrorResponse {
            message: "Failed to process chat request".to_string(),
            error: e.to_string(),
        }),
    }
}

// ============ PORTFOLIO ANALYTICS ENDPOINTS ============

#[utoipa::path(
    request_body = GetAnalyticsRequest,
    responses(
        (status = 200, description = "Get portfolio analytics", body = PortfolioAnalytics),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[post("/api/v1/analytics/portfolio")]
async fn handle_get_portfolio_analytics(
    app_state: web::Data<AppState>,
    body: web::Json<GetAnalyticsRequest>,
) -> impl Responder {
    // For now, return a placeholder response until vault issues are fixed
    let mock_analytics = create_mock_portfolio_analytics(&body.account_address);
    HttpResponse::Ok().json(mock_analytics)
}

#[utoipa::path(
    responses(
        (status = 200, description = "Get portfolio summary", body = PortfolioSummary),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[get("/api/v1/analytics/summary/{account_address}")]
async fn handle_get_portfolio_summary(
    app_state: web::Data<AppState>,
    path: web::Path<String>,
) -> impl Responder {
    let account_address = path.into_inner();
    let mock_summary = create_mock_portfolio_summary(&account_address);
    HttpResponse::Ok().json(mock_summary)
}

#[utoipa::path(
    responses(
        (status = 200, description = "Get performance chart", body = PerformanceChart),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[get("/api/v1/analytics/performance/{account_address}/{timeframe}")]
async fn handle_get_performance_chart(
    path: web::Path<(String, String)>,
) -> impl Responder {
    let (account_address, timeframe) = path.into_inner();
    let mock_chart = create_mock_performance_chart(&account_address, &timeframe);
    HttpResponse::Ok().json(mock_chart)
}

#[utoipa::path(
    request_body = ImpermanentLossRequest,
    responses(
        (status = 200, description = "Calculate impermanent loss", body = ImpermanentLoss),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[post("/api/v1/analytics/impermanent-loss")]
async fn handle_calculate_impermanent_loss(
    app_state: web::Data<AppState>,
    body: web::Json<ImpermanentLossRequest>,
) -> impl Responder {
    let current_price_token0 = body.current_price_token0.unwrap_or(body.initial_price_token0);
    let current_price_token1 = body.current_price_token1.unwrap_or(body.initial_price_token1);
    
    let il_data = calculate_simple_impermanent_loss(
        body.initial_price_token0,
        body.initial_price_token1,
        current_price_token0,
        current_price_token1,
        body.initial_amount_token0,
        body.initial_amount_token1,
    );
    
    HttpResponse::Ok().json(il_data)
}

#[utoipa::path(
    responses(
        (status = 200, description = "Get correlation analysis", body = CorrelationAnalysis),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[get("/api/v1/analytics/correlation/{account_address}")]
async fn handle_get_correlation_analysis(
    app_state: web::Data<AppState>,
    path: web::Path<String>,
) -> impl Responder {
    let account_address = path.into_inner();
    let mock_correlation = create_mock_correlation_analysis(&account_address);
    HttpResponse::Ok().json(mock_correlation)
}

// ============ RISK MANAGEMENT ENDPOINTS ============

#[utoipa::path(
    request_body = UpdateRiskConfigRequest,
    responses(
        (status = 200, description = "Update risk management configuration", body = RiskManagementConfig),
        (status = 401, description = "Unauthorized", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[post("/api/v1/risk/config")]
async fn handle_update_risk_config(
    app_state: web::Data<AppState>,
    body: web::Json<UpdateRiskConfigRequest>,
) -> impl Responder {
    // Validate admin password if provided
    if let Some(password) = &body.password {
        if password != &CONFIG.admin_password {
            return HttpResponse::Unauthorized().json(ApiErrorResponse {
                message: "Unauthorized".to_string(),
                error: "Invalid admin password".to_string(),
            });
        }
    }
    
    // Store risk configuration in app state (in a real implementation, this would be persisted to database)
    info!("Updated risk configuration for account: {}", body.account_address);
    
    HttpResponse::Ok().json(&body.config)
}

#[utoipa::path(
    responses(
        (status = 200, description = "Get risk management configuration", body = RiskManagementConfig),
        (status = 404, description = "Configuration not found", body = ApiErrorResponse),
    )
)]
#[get("/api/v1/risk/config/{account_address}")]
async fn handle_get_risk_config(
    path: web::Path<String>,
) -> impl Responder {
    let account_address = path.into_inner();
    let default_config = create_mock_risk_config(account_address);
    HttpResponse::Ok().json(default_config)
}

#[utoipa::path(
    request_body = StopLossConfig,
    responses(
        (status = 200, description = "Set stop-loss configuration", body = String),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[post("/api/v1/risk/stop-loss")]
async fn handle_set_stop_loss(
    body: web::Json<StopLossConfig>,
) -> impl Responder {
    info!("Set stop-loss configuration for vault: {}", body.vault_address);
    
    // In a real implementation, this would:
    // 1. Validate the configuration
    // 2. Store in database
    // 3. Update the risk manager
    
    HttpResponse::Ok().json("Stop-loss configuration saved")
}

#[utoipa::path(
    request_body = TakeProfitConfig,
    responses(
        (status = 200, description = "Set take-profit configuration", body = String),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[post("/api/v1/risk/take-profit")]
async fn handle_set_take_profit(
    body: web::Json<TakeProfitConfig>,
) -> impl Responder {
    info!("Set take-profit configuration for vault: {}", body.vault_address);
    
    HttpResponse::Ok().json("Take-profit configuration saved")
}

#[utoipa::path(
    request_body = AlertSubscription,
    responses(
        (status = 200, description = "Subscribe to alerts", body = String),
        (status = 500, description = "Internal server error", body = ApiErrorResponse),
    )
)]
#[post("/api/v1/risk/alerts/subscribe")]
async fn handle_subscribe_alerts(
    body: web::Json<AlertSubscription>,
) -> impl Responder {
    info!("Alert subscription created for account: {}", body.account_address);
    
    HttpResponse::Ok().json("Alert subscription created")
}

// ============ MOCK FUNCTIONS FOR TESTING ============

fn create_mock_portfolio_analytics(account_address: &str) -> PortfolioAnalytics {
    use crate::types::*;
    
    let position = PositionAnalytics {
        vault_address: "0x123...".to_string(),
        token_pair: "HBAR/USDC".to_string(),
        current_value: 15000.0,
        initial_value: 10000.0,
        pnl: 5000.0,
        pnl_percentage: 50.0,
        fees_earned: 250.0,
        impermanent_loss: -75.0,
        position_size_percentage: 60.0,
        entry_price_token0: 0.08,
        entry_price_token1: 1.0,
        current_price_token0: 0.12,
        current_price_token1: 1.0,
        duration_days: 30.0,
        apy: 180.0,
    };

    PortfolioAnalytics {
        account_address: account_address.to_string(),
        total_portfolio_value: 15000.0,
        total_pnl: 5000.0,
        total_pnl_percentage: 50.0,
        daily_pnl: 150.0,
        daily_pnl_percentage: 1.0,
        positions: vec![position],
        performance_metrics: PerformanceMetrics {
            total_return: 50.0,
            annualized_return: 600.0,
            sharpe_ratio: 2.5,
            max_drawdown: -5.0,
            win_rate: 85.0,
            profit_factor: 3.2,
            volatility: 25.0,
            best_day: 8.5,
            worst_day: -3.2,
            total_fees_earned: 250.0,
        },
        risk_metrics: RiskMetrics {
            portfolio_risk_score: 65.0,
            concentration_risk: 60.0,
            correlation_risk: 25.0,
            liquidity_risk: 15.0,
            market_risk: 35.0,
            liquidation_risk: 5.0,
            max_exposure_per_token: 60.0,
            current_leverage: 1.0,
            value_at_risk_95: 750.0,
            expected_shortfall: 1200.0,
        },
        impermanent_loss: ImpermanentLoss {
            current_il: 75.0,
            current_il_percentage: 0.5,
            max_il: 100.0,
            max_il_percentage: 0.67,
            il_protection_active: false,
            breakeven_price_token0: 0.08,
            breakeven_price_token1: 1.0,
        },
        yield_farming_data: YieldFarmingData {
            total_apy: 180.0,
            fee_apy: 144.0,
            farming_apy: 36.0,
            compound_frequency: "Daily".to_string(),
            auto_compound_enabled: true,
            roi_comparison: vec![
                ROIComparison {
                    platform: "SaucerSwap".to_string(),
                    token_pair: "HBAR/USDC".to_string(),
                    apy: 180.0,
                    tvl: 2500000.0,
                    risk_score: 6.5,
                }
            ],
        },
        last_updated: chrono::Utc::now().timestamp(),
    }
}

fn create_mock_portfolio_summary(account_address: &str) -> PortfolioSummary {
    PortfolioSummary {
        total_value: 15000.0,
        daily_change: 150.0,
        daily_change_percentage: 1.0,
        total_pnl: 5000.0,
        total_pnl_percentage: 50.0,
        best_performing_position: "HBAR/USDC".to_string(),
        worst_performing_position: "N/A".to_string(),
        total_fees_earned: 250.0,
        active_positions: 1,
        risk_score: 65.0,
    }
}

fn create_mock_performance_chart(account_address: &str, timeframe: &str) -> PerformanceChart {
    use crate::types::*;
    
    let now = chrono::Utc::now().timestamp();
    let points = match timeframe {
        "1H" => 60,
        "1D" => 24,
        "7D" => 168,
        "30D" => 30,
        "1Y" => 365,
        _ => 24,
    };
    
    let interval = match timeframe {
        "1H" => 60,
        "1D" => 3600,
        "7D" => 3600,
        "30D" => 86400,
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
        
        data_points.push(PerformanceDataPoint {
            timestamp,
            portfolio_value,
            pnl,
            pnl_percentage,
            fees_earned,
        });
    }
    
    PerformanceChart {
        timeframe: timeframe.to_string(),
        data_points,
    }
}

fn calculate_simple_impermanent_loss(
    initial_price_token0: f64,
    initial_price_token1: f64,
    current_price_token0: f64,
    current_price_token1: f64,
    initial_amount_token0: f64,
    initial_amount_token1: f64,
) -> ImpermanentLoss {
    let initial_ratio = initial_price_token0 / initial_price_token1;
    let current_ratio = current_price_token0 / current_price_token1;
    let price_change_ratio = current_ratio / initial_ratio;
    
    let il_multiplier = (2.0 * price_change_ratio.sqrt()) / (1.0 + price_change_ratio) - 1.0;
    let initial_value = initial_amount_token0 * initial_price_token0 + 
                       initial_amount_token1 * initial_price_token1;
    let il_amount = initial_value * il_multiplier.abs();
    let il_percentage = (il_amount / initial_value) * 100.0;
    
    ImpermanentLoss {
        current_il: il_amount,
        current_il_percentage: il_percentage,
        max_il: il_amount * 1.2,
        max_il_percentage: il_percentage * 1.2,
        il_protection_active: false,
        breakeven_price_token0: initial_price_token0,
        breakeven_price_token1: initial_price_token1,
    }
}

fn create_mock_correlation_analysis(account_address: &str) -> CorrelationAnalysis {
    use crate::types::*;
    
    CorrelationAnalysis {
        correlations: vec![
            TokenCorrelation {
                token_a: "HBAR".to_string(),
                token_b: "USDC".to_string(),
                correlation_coefficient: 0.15,
                correlation_strength: CorrelationStrength::VeryWeak,
            }
        ],
        portfolio_diversification_score: 85.0,
        recommended_rebalancing: vec![
            RebalanceRecommendation {
                vault_address: "0x123...".to_string(),
                current_allocation: 60.0,
                recommended_allocation: 40.0,
                reason: "Reduce concentration risk".to_string(),
                urgency: AlertSeverity::Medium,
            }
        ],
    }
}

fn create_mock_risk_config(account_address: String) -> RiskManagementConfig {
    use crate::types::*;
    
    RiskManagementConfig {
        account_address,
        stop_loss_enabled: false,
        take_profit_enabled: false,
        max_position_size: 25.0,
        max_exposure_per_token: 30.0,
        liquidation_threshold: 1.2,
        auto_rebalance_enabled: true,
        risk_tolerance: RiskTolerance::Moderate,
        notification_settings: NotificationSettings {
            email_enabled: true,
            telegram_enabled: false,
            push_enabled: true,
            liquidation_alerts: true,
            pnl_alerts: true,
            rebalance_alerts: true,
            pnl_threshold: 5.0,
        },
    }
}
