use alloy::{primitives::utils::format_units, providers::Provider};
use color_eyre::eyre::Result;
use std::collections::HashMap;
use tracing::{info, warn, error};

use crate::{
    types::{
        EvmProvider, VaultDetails, PortfolioAnalytics, PositionAnalytics, 
        PerformanceMetrics, RiskMetrics, ImpermanentLoss, YieldFarmingData,
        ROIComparison, PerformanceChart, PerformanceDataPoint, PortfolioSummary,
        CorrelationAnalysis, TokenCorrelation, CorrelationStrength, AlertSeverity
    },
    helpers::vault::{get_vault_token_balance_for_calculations, get_vault_details},
    core::coingecko::get_token_price_history,
};

/// Calculate comprehensive portfolio analytics for a given account
pub async fn calculate_portfolio_analytics(
    provider: &EvmProvider,
    account_address: &str,
    vault_addresses: &[String],
    timeframe: Option<&str>,
) -> Result<PortfolioAnalytics> {
    info!("Calculating portfolio analytics for account: {}", account_address);
    
    let mut position_analytics = Vec::new();
    let mut total_portfolio_value = 0.0;
    let mut total_fees_earned = 0.0;
    let mut vault_data = Vec::new();

    // Collect data for each vault position
    for vault_address in vault_addresses {
        match calculate_position_analytics(provider, vault_address, account_address).await {
            Ok((position, vault_details)) => {
                total_portfolio_value += position.current_value;
                total_fees_earned += position.fees_earned;
                position_analytics.push(position);
                vault_data.push(vault_details);
            }
            Err(e) => {
                warn!("Failed to calculate analytics for vault {}: {}", vault_address, e);
            }
        }
    }

    // Calculate performance metrics
    let performance_metrics = calculate_performance_metrics(&position_analytics).await?;
    
    // Calculate risk metrics
    let risk_metrics = calculate_risk_metrics(&position_analytics, &vault_data).await?;
    
    // Calculate impermanent loss
    let impermanent_loss = calculate_total_impermanent_loss(&position_analytics).await?;
    
    // Calculate yield farming data
    let yield_farming_data = calculate_yield_farming_data(&position_analytics, &vault_data).await?;

    // Calculate total P&L
    let total_initial_value: f64 = position_analytics.iter().map(|p| p.initial_value).sum();
    let total_pnl = total_portfolio_value - total_initial_value;
    let total_pnl_percentage = if total_initial_value > 0.0 {
        (total_pnl / total_initial_value) * 100.0
    } else {
        0.0
    };

    // For simplicity, using same as total PnL for daily (would need historical data for accurate daily calculation)
    let daily_pnl = total_pnl;
    let daily_pnl_percentage = total_pnl_percentage;

    Ok(PortfolioAnalytics {
        account_address: account_address.to_string(),
        total_portfolio_value,
        total_pnl,
        total_pnl_percentage,
        daily_pnl,
        daily_pnl_percentage,
        positions: position_analytics,
        performance_metrics,
        risk_metrics,
        impermanent_loss,
        yield_farming_data,
        last_updated: chrono::Utc::now().timestamp(),
    })
}

/// Calculate analytics for a single position
async fn calculate_position_analytics(
    provider: &EvmProvider,
    vault_address: &str,
    account_address: &str,
) -> Result<(PositionAnalytics, VaultDetails)> {
    let vault_details = get_vault_details(provider, vault_address).await?;
    let vault_balances = get_vault_token_balance_for_calculations(provider, &vault_details).await?;

    // Get user's shares in the vault (simplified - would need actual user balance)
    let user_shares = 1000.0; // Placeholder - would query actual user shares
    let total_shares = vault_details.total_supply;
    let user_percentage = if total_shares > 0.0 { user_shares / total_shares } else { 0.0 };

    // Calculate user's portion of the vault
    let user_token0_amount = vault_balances.token0_balance * user_percentage;
    let user_token1_amount = vault_balances.token1_balance * user_percentage;
    
    let current_value = (user_token0_amount * vault_details.pool.price0) + 
                       (user_token1_amount * vault_details.pool.price1);
    
    // Simplified initial value calculation (would need historical data)
    let initial_value = current_value * 0.9; // Assuming 10% gain for demo
    
    let pnl = current_value - initial_value;
    let pnl_percentage = if initial_value > 0.0 { (pnl / initial_value) * 100.0 } else { 0.0 };
    
    // Calculate fees earned (simplified)
    let fees_earned = vault_details.position.fees0 * user_percentage + 
                     vault_details.position.fees1 * user_percentage;
    
    // Calculate impermanent loss (simplified)
    let impermanent_loss = calculate_position_impermanent_loss(
        vault_details.pool.price0,
        vault_details.pool.price1,
        user_token0_amount,
        user_token1_amount,
    );
    
    // Duration calculation (simplified)
    let duration_days = 30.0; // Placeholder
    
    // APY calculation
    let apy = if initial_value > 0.0 && duration_days > 0.0 {
        ((pnl + fees_earned) / initial_value) * (365.0 / duration_days) * 100.0
    } else {
        0.0
    };

    let position = PositionAnalytics {
        vault_address: vault_address.to_string(),
        token_pair: format!("{}/{}", vault_details.pool.token0.symbol, vault_details.pool.token1.symbol),
        current_value,
        initial_value,
        pnl,
        pnl_percentage,
        fees_earned,
        impermanent_loss,
        position_size_percentage: (current_value / 10000.0) * 100.0, // Assuming 10k portfolio
        entry_price_token0: vault_details.pool.price0 * 0.95, // Simplified
        entry_price_token1: vault_details.pool.price1 * 0.95, // Simplified
        current_price_token0: vault_details.pool.price0,
        current_price_token1: vault_details.pool.price1,
        duration_days,
        apy,
    };

    Ok((position, vault_details))
}

/// Calculate overall performance metrics
async fn calculate_performance_metrics(positions: &[PositionAnalytics]) -> Result<PerformanceMetrics> {
    let total_initial: f64 = positions.iter().map(|p| p.initial_value).sum();
    let total_current: f64 = positions.iter().map(|p| p.current_value).sum();
    let total_fees: f64 = positions.iter().map(|p| p.fees_earned).sum();
    
    let total_return = if total_initial > 0.0 {
        ((total_current - total_initial) / total_initial) * 100.0
    } else {
        0.0
    };
    
    let annualized_return = total_return * (365.0 / 30.0); // Simplified
    
    // Simplified metrics (would need more historical data for accurate calculations)
    Ok(PerformanceMetrics {
        total_return,
        annualized_return,
        sharpe_ratio: 1.2, // Placeholder
        max_drawdown: -5.0, // Placeholder
        win_rate: 75.0, // Placeholder
        profit_factor: 2.1, // Placeholder
        volatility: 15.0, // Placeholder
        best_day: 8.5, // Placeholder
        worst_day: -3.2, // Placeholder
        total_fees_earned: total_fees,
    })
}

/// Calculate risk metrics for the portfolio
async fn calculate_risk_metrics(positions: &[PositionAnalytics], vault_data: &[VaultDetails]) -> Result<RiskMetrics> {
    let total_value: f64 = positions.iter().map(|p| p.current_value).sum();
    
    // Calculate concentration risk
    let max_position_size = positions.iter()
        .map(|p| p.current_value)
        .fold(0.0, f64::max);
    let concentration_risk = if total_value > 0.0 { (max_position_size / total_value) * 100.0 } else { 0.0 };
    
    // Portfolio risk score (simplified calculation)
    let portfolio_risk_score = (concentration_risk + 20.0).min(100.0);
    
    Ok(RiskMetrics {
        portfolio_risk_score,
        concentration_risk,
        correlation_risk: 25.0, // Placeholder
        liquidity_risk: 15.0, // Placeholder
        market_risk: 30.0, // Placeholder
        liquidation_risk: 5.0, // Placeholder
        max_exposure_per_token: 50.0, // Placeholder
        current_leverage: 1.0, // Placeholder
        value_at_risk_95: total_value * 0.05, // 5% VaR
        expected_shortfall: total_value * 0.08, // 8% ES
    })
}

/// Calculate total impermanent loss across positions
async fn calculate_total_impermanent_loss(positions: &[PositionAnalytics]) -> Result<ImpermanentLoss> {
    let total_il: f64 = positions.iter().map(|p| p.impermanent_loss).sum();
    let total_value: f64 = positions.iter().map(|p| p.current_value).sum();
    
    let current_il_percentage = if total_value > 0.0 { (total_il / total_value) * 100.0 } else { 0.0 };
    
    Ok(ImpermanentLoss {
        current_il: total_il,
        current_il_percentage,
        max_il: total_il * 1.5, // Placeholder for max IL observed
        max_il_percentage: current_il_percentage * 1.5,
        il_protection_active: false, // Would be configurable
        breakeven_price_token0: 100.0, // Placeholder
        breakeven_price_token1: 0.01, // Placeholder
    })
}

/// Calculate yield farming data
async fn calculate_yield_farming_data(positions: &[PositionAnalytics], vault_data: &[VaultDetails]) -> Result<YieldFarmingData> {
    let weighted_apy = if !positions.is_empty() {
        let total_value: f64 = positions.iter().map(|p| p.current_value).sum();
        positions.iter()
            .map(|p| p.apy * (p.current_value / total_value))
            .sum()
    } else {
        0.0
    };
    
    // Create ROI comparisons (would fetch from external APIs in real implementation)
    let roi_comparison = vec![
        ROIComparison {
            platform: "SaucerSwap".to_string(),
            token_pair: "HBAR/USDC".to_string(),
            apy: weighted_apy,
            tvl: 1000000.0,
            risk_score: 6.5,
        },
        ROIComparison {
            platform: "Uniswap V3".to_string(),
            token_pair: "HBAR/USDC".to_string(),
            apy: weighted_apy * 0.9,
            tvl: 5000000.0,
            risk_score: 7.0,
        },
    ];

    Ok(YieldFarmingData {
        total_apy: weighted_apy,
        fee_apy: weighted_apy * 0.8, // Assume 80% from fees
        farming_apy: weighted_apy * 0.2, // Assume 20% from farming rewards
        compound_frequency: "Daily".to_string(),
        auto_compound_enabled: true,
        roi_comparison,
    })
}

/// Calculate impermanent loss for a position
fn calculate_position_impermanent_loss(
    current_price_token0: f64,
    current_price_token1: f64,
    amount_token0: f64,
    amount_token1: f64,
) -> f64 {
    // Simplified IL calculation
    // IL = (2 * sqrt(price_ratio) / (1 + price_ratio)) - 1
    let price_ratio = current_price_token0 / current_price_token1;
    let il_multiplier = (2.0 * price_ratio.sqrt()) / (1.0 + price_ratio) - 1.0;
    
    let total_value = amount_token0 * current_price_token0 + amount_token1 * current_price_token1;
    total_value * il_multiplier.abs()
}

/// Calculate impermanent loss for given parameters
pub async fn calculate_impermanent_loss_detailed(
    initial_price_token0: f64,
    initial_price_token1: f64,
    current_price_token0: f64,
    current_price_token1: f64,
    initial_amount_token0: f64,
    initial_amount_token1: f64,
) -> Result<ImpermanentLoss> {
    // Calculate initial value
    let initial_value = initial_amount_token0 * initial_price_token0 + 
                       initial_amount_token1 * initial_price_token1;
    
    // Calculate what the value would be if just holding
    let hold_value = initial_amount_token0 * current_price_token0 + 
                    initial_amount_token1 * current_price_token1;
    
    // Calculate price ratios
    let initial_ratio = initial_price_token0 / initial_price_token1;
    let current_ratio = current_price_token0 / current_price_token1;
    let price_change_ratio = current_ratio / initial_ratio;
    
    // Calculate IL using standard formula
    let il_multiplier = (2.0 * price_change_ratio.sqrt()) / (1.0 + price_change_ratio) - 1.0;
    let il_amount = initial_value * il_multiplier.abs();
    let il_percentage = (il_amount / initial_value) * 100.0;
    
    Ok(ImpermanentLoss {
        current_il: il_amount,
        current_il_percentage: il_percentage,
        max_il: il_amount * 1.2, // Estimate max IL
        max_il_percentage: il_percentage * 1.2,
        il_protection_active: false,
        breakeven_price_token0: initial_price_token0,
        breakeven_price_token1: initial_price_token1,
    })
}

/// Generate performance chart data
pub async fn generate_performance_chart(
    account_address: &str,
    timeframe: &str,
) -> Result<PerformanceChart> {
    let now = chrono::Utc::now().timestamp();
    let points = match timeframe {
        "1H" => 60,    // 60 points for 1 hour (1 minute intervals)
        "1D" => 24,    // 24 points for 1 day (1 hour intervals)
        "7D" => 168,   // 168 points for 7 days (1 hour intervals)
        "30D" => 30,   // 30 points for 30 days (1 day intervals)
        "1Y" => 365,   // 365 points for 1 year (1 day intervals)
        _ => 24,       // Default to 24 points
    };
    
    let interval = match timeframe {
        "1H" => 60,        // 1 minute
        "1D" => 3600,      // 1 hour
        "7D" => 3600,      // 1 hour
        "30D" => 86400,    // 1 day
        "1Y" => 86400,     // 1 day
        _ => 3600,         // Default to 1 hour
    };
    
    let mut data_points = Vec::new();
    let base_value = 10000.0; // Starting portfolio value
    
    for i in 0..points {
        let timestamp = now - ((points - 1 - i) as i64 * interval);
        
        // Generate realistic-looking data with some volatility
        let progress = i as f64 / points as f64;
        let trend = base_value * (1.0 + progress * 0.1); // 10% growth trend
        let volatility = (timestamp as f64 / 1000.0).sin() * base_value * 0.02; // 2% volatility
        let portfolio_value = trend + volatility;
        
        let pnl = portfolio_value - base_value;
        let pnl_percentage = (pnl / base_value) * 100.0;
        let fees_earned = progress * 50.0; // Accumulating fees
        
        data_points.push(PerformanceDataPoint {
            timestamp,
            portfolio_value,
            pnl,
            pnl_percentage,
            fees_earned,
        });
    }
    
    Ok(PerformanceChart {
        timeframe: timeframe.to_string(),
        data_points,
    })
}

/// Generate portfolio summary
pub async fn generate_portfolio_summary(analytics: &PortfolioAnalytics) -> Result<PortfolioSummary> {
    let best_position = analytics.positions
        .iter()
        .max_by(|a, b| a.pnl_percentage.partial_cmp(&b.pnl_percentage).unwrap())
        .map(|p| p.token_pair.clone())
        .unwrap_or_else(|| "N/A".to_string());
    
    let worst_position = analytics.positions
        .iter()
        .min_by(|a, b| a.pnl_percentage.partial_cmp(&b.pnl_percentage).unwrap())
        .map(|p| p.token_pair.clone())
        .unwrap_or_else(|| "N/A".to_string());
    
    Ok(PortfolioSummary {
        total_value: analytics.total_portfolio_value,
        daily_change: analytics.daily_pnl,
        daily_change_percentage: analytics.daily_pnl_percentage,
        total_pnl: analytics.total_pnl,
        total_pnl_percentage: analytics.total_pnl_percentage,
        best_performing_position: best_position,
        worst_performing_position: worst_position,
        total_fees_earned: analytics.performance_metrics.total_fees_earned,
        active_positions: analytics.positions.len() as i32,
        risk_score: analytics.risk_metrics.portfolio_risk_score,
    })
}

/// Calculate correlation analysis between positions
pub async fn calculate_correlation_analysis(positions: &[PositionAnalytics]) -> Result<CorrelationAnalysis> {
    let mut correlations = Vec::new();
    
    // Calculate pairwise correlations (simplified - would need historical price data)
    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            let token_a = &positions[i].token_pair;
            let token_b = &positions[j].token_pair;
            
            // Simplified correlation calculation (placeholder)
            let correlation_coefficient = 0.3; // Would calculate from historical data
            
            let correlation_strength = match correlation_coefficient.abs() {
                x if x <= 0.2 => CorrelationStrength::VeryWeak,
                x if x <= 0.4 => CorrelationStrength::Weak,
                x if x <= 0.6 => CorrelationStrength::Moderate,
                x if x <= 0.8 => CorrelationStrength::Strong,
                _ => CorrelationStrength::VeryStrong,
            };
            
            correlations.push(TokenCorrelation {
                token_a: token_a.clone(),
                token_b: token_b.clone(),
                correlation_coefficient,
                correlation_strength,
            });
        }
    }
    
    // Calculate diversification score
    let avg_correlation = if !correlations.is_empty() {
        correlations.iter().map(|c| c.correlation_coefficient.abs()).sum::<f64>() / correlations.len() as f64
    } else {
        0.0
    };
    
    let diversification_score = (1.0 - avg_correlation) * 100.0;
    
    // Generate rebalance recommendations
    let recommended_rebalancing = positions
        .iter()
        .filter(|p| p.position_size_percentage > 40.0) // Over-allocated positions
        .map(|p| crate::types::RebalanceRecommendation {
            vault_address: p.vault_address.clone(),
            current_allocation: p.position_size_percentage,
            recommended_allocation: 25.0, // Target allocation
            reason: format!("Position is over-allocated at {:.1}%", p.position_size_percentage),
            urgency: if p.position_size_percentage > 60.0 { 
                AlertSeverity::High 
            } else { 
                AlertSeverity::Medium 
            },
        })
        .collect();
    
    Ok(CorrelationAnalysis {
        correlations,
        portfolio_diversification_score: diversification_score,
        recommended_rebalancing,
    })
}