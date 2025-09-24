use actix_web::web;
use alloy::primitives::{Address, U256};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::state::AppState;

pub type EvmProvider = alloy::providers::fillers::FillProvider<
    alloy::providers::fillers::JoinFill<
        alloy::providers::fillers::JoinFill<
            alloy::providers::fillers::JoinFill<
                alloy::providers::Identity,
                alloy::providers::fillers::JoinFill<
                    alloy::providers::fillers::GasFiller,
                    alloy::providers::fillers::JoinFill<
                        alloy::providers::fillers::BlobGasFiller,
                        alloy::providers::fillers::JoinFill<
                            alloy::providers::fillers::NonceFiller,
                            alloy::providers::fillers::ChainIdFiller,
                        >,
                    >,
                >,
            >,
            alloy::providers::fillers::ChainIdFiller,
        >,
        alloy::providers::fillers::WalletFiller<alloy::network::EthereumWallet>,
    >,
    alloy::providers::RootProvider,
>;

pub type WebAppState = web::Data<AppState>;

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct VaultDetails {
    pub address: String,
    pub pool: Pool,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub total_supply: f64,
    pub lower_tick: i32,
    pub upper_tick: i32,
    pub is_active: bool,
    pub is_vault_tokens_associated: bool,
    pub position: Position,
    pub tvl: VaultTVL,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct Pool {
    pub address: String,
    pub token0: Token,
    pub token1: Token,
    pub fee: f64,
    pub tick_spacing: i32,
    pub current_tick: i32,
    #[schema(value_type = String)]
    pub sqrt_price_x96: U256,
    pub price1: f64,
    pub price0: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct Token {
    pub address: String,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub is_native_wrapper: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TickRange {
    pub curent_tick: i32,
    pub lower_tick: i32,
    pub upper_tick: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct Position {
    pub tick_lower: i32,
    pub tick_upper: i32,
    pub liquidity: u128,
    pub amount0: f64,
    pub amount1: f64,
    pub fees0: f64,
    pub fees1: f64,
}

impl Default for Position {
    fn default() -> Self {
        Self {
            tick_lower: 0,
            tick_upper: 0,
            liquidity: 0,
            amount0: 0.0,
            amount1: 0.0,
            fees0: 0.0,
            fees1: 0.0,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VaultTokenBalances {
    pub token0_balance: f64,
    pub token1_balance: f64,
    pub token0_balance_u256: U256,
    pub token1_balance_u256: U256,
}

#[derive(Debug, Clone)]
pub struct PrepareSwapArgs {
    pub exact_amount_out: f64,
    pub parsed_exact_amount_out: U256,
    pub token_in: Token,
    pub token_out: Token,
    pub is_swap_0_to_1: bool,
    pub max_amount_in: U256,
    pub formatted_max_amount_in: f64,
}

/// Top-level config struct matching the TOML file structure
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TomlConfig {
    pub rpc_url: String,
    pub chain_id: u64,
    pub non_fungible_position_manager_address: String,
    pub hbar_evm_address: String,
    pub vaults: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct AdminAssociateVaultTokensRequest {
    pub password: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct ApiErrorResponse {
    pub message: String,
    pub error: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CoingeckoOhlcvRes {
    data: CoingeckoResData,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CoingeckoResData {
    pub id: String,
    pub attributes: CoingeckoResDataAttributes,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CoingeckoResDataAttributes {
    pub ohlcv_list: Vec<OhlcvEntry>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OhlcvEntry(
    i64, // timestamp (UNIX)
    f64, // open
    f64, // high
    f64, // low
    f64, // close
    f64, // volume
);

#[derive(Debug, Serialize, Deserialize)]
pub struct AiStrategyResponse {
    pub rebalance_required: bool,
    pub new_price_range: PriceRange,
    pub analysis: String,
    pub market_outlook: String,
    pub confidence_score: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PriceRange {
    pub lower_price: f64,
    pub upper_price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct VaultTVL {
    pub tvl0: f64,
    pub tvl1: f64,
}

#[derive(serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct ChatRequest {
    pub message: String,
    pub network: Option<String>,
    pub account_address: String,
}

// ============ PORTFOLIO ANALYTICS TYPES ============

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct PortfolioAnalytics {
    pub account_address: String,
    pub total_portfolio_value: f64,
    pub total_pnl: f64,
    pub total_pnl_percentage: f64,
    pub daily_pnl: f64,
    pub daily_pnl_percentage: f64,
    pub positions: Vec<PositionAnalytics>,
    pub performance_metrics: PerformanceMetrics,
    pub risk_metrics: RiskMetrics,
    pub impermanent_loss: ImpermanentLoss,
    pub yield_farming_data: YieldFarmingData,
    pub last_updated: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct PositionAnalytics {
    pub vault_address: String,
    pub token_pair: String,
    pub current_value: f64,
    pub initial_value: f64,
    pub pnl: f64,
    pub pnl_percentage: f64,
    pub fees_earned: f64,
    pub impermanent_loss: f64,
    pub position_size_percentage: f64,
    pub entry_price_token0: f64,
    pub entry_price_token1: f64,
    pub current_price_token0: f64,
    pub current_price_token1: f64,
    pub duration_days: f64,
    pub apy: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct PerformanceMetrics {
    pub total_return: f64,
    pub annualized_return: f64,
    pub sharpe_ratio: f64,
    pub max_drawdown: f64,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub volatility: f64,
    pub best_day: f64,
    pub worst_day: f64,
    pub total_fees_earned: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct RiskMetrics {
    pub portfolio_risk_score: f64, // 0-100 scale
    pub concentration_risk: f64,
    pub correlation_risk: f64,
    pub liquidity_risk: f64,
    pub market_risk: f64,
    pub liquidation_risk: f64,
    pub max_exposure_per_token: f64,
    pub current_leverage: f64,
    pub value_at_risk_95: f64,
    pub expected_shortfall: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct ImpermanentLoss {
    pub current_il: f64,
    pub current_il_percentage: f64,
    pub max_il: f64,
    pub max_il_percentage: f64,
    pub il_protection_active: bool,
    pub breakeven_price_token0: f64,
    pub breakeven_price_token1: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct YieldFarmingData {
    pub total_apy: f64,
    pub fee_apy: f64,
    pub farming_apy: f64,
    pub compound_frequency: String,
    pub auto_compound_enabled: bool,
    pub roi_comparison: Vec<ROIComparison>,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct ROIComparison {
    pub platform: String,
    pub token_pair: String,
    pub apy: f64,
    pub tvl: f64,
    pub risk_score: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct PerformanceChart {
    pub timeframe: String, // "1H", "1D", "7D", "30D", "1Y"
    pub data_points: Vec<PerformanceDataPoint>,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct PerformanceDataPoint {
    pub timestamp: i64,
    pub portfolio_value: f64,
    pub pnl: f64,
    pub pnl_percentage: f64,
    pub fees_earned: f64,
}

// ============ RISK MANAGEMENT TYPES ============

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct RiskManagementConfig {
    pub account_address: String,
    pub stop_loss_enabled: bool,
    pub take_profit_enabled: bool,
    pub max_position_size: f64,
    pub max_exposure_per_token: f64,
    pub liquidation_threshold: f64,
    pub auto_rebalance_enabled: bool,
    pub risk_tolerance: RiskTolerance,
    pub notification_settings: NotificationSettings,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub enum RiskTolerance {
    Conservative,
    Moderate,
    Aggressive,
    Custom,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct NotificationSettings {
    pub email_enabled: bool,
    pub telegram_enabled: bool,
    pub push_enabled: bool,
    pub liquidation_alerts: bool,
    pub pnl_alerts: bool,
    pub rebalance_alerts: bool,
    pub pnl_threshold: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct StopLossConfig {
    pub vault_address: String,
    pub enabled: bool,
    pub stop_loss_percentage: f64,
    pub trailing_stop: bool,
    pub trailing_distance: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct TakeProfitConfig {
    pub vault_address: String,
    pub enabled: bool,
    pub take_profit_percentage: f64,
    pub partial_take_profit: bool,
    pub profit_levels: Vec<ProfitLevel>,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct ProfitLevel {
    pub percentage: f64,
    pub sell_percentage: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct PositionSizing {
    pub vault_address: String,
    pub max_position_size: f64,
    pub kelly_criterion: f64,
    pub risk_per_trade: f64,
    pub position_correlation: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct LiquidationAlert {
    pub vault_address: String,
    pub current_health_factor: f64,
    pub liquidation_price_token0: f64,
    pub liquidation_price_token1: f64,
    pub time_to_liquidation: f64, // hours
    pub severity: AlertSeverity,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct CorrelationAnalysis {
    pub correlations: Vec<TokenCorrelation>,
    pub portfolio_diversification_score: f64,
    pub recommended_rebalancing: Vec<RebalanceRecommendation>,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct TokenCorrelation {
    pub token_a: String,
    pub token_b: String,
    pub correlation_coefficient: f64,
    pub correlation_strength: CorrelationStrength,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub enum CorrelationStrength {
    VeryWeak,    // 0.0 - 0.2
    Weak,        // 0.2 - 0.4
    Moderate,    // 0.4 - 0.6
    Strong,      // 0.6 - 0.8
    VeryStrong,  // 0.8 - 1.0
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct RebalanceRecommendation {
    pub vault_address: String,
    pub current_allocation: f64,
    pub recommended_allocation: f64,
    pub reason: String,
    pub urgency: AlertSeverity,
}

// ============ API REQUEST/RESPONSE TYPES ============

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct GetAnalyticsRequest {
    pub account_address: String,
    pub timeframe: Option<String>,
    pub include_charts: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct UpdateRiskConfigRequest {
    pub account_address: String,
    pub config: RiskManagementConfig,
    pub password: Option<String>, // For admin operations
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct ImpermanentLossRequest {
    pub vault_address: String,
    pub initial_price_token0: f64,
    pub initial_price_token1: f64,
    pub current_price_token0: Option<f64>,
    pub current_price_token1: Option<f64>,
    pub initial_amount_token0: f64,
    pub initial_amount_token1: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct AlertSubscription {
    pub account_address: String,
    pub alert_type: AlertType,
    pub threshold: f64,
    pub notification_method: NotificationMethod,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub enum AlertType {
    PnL,
    Liquidation,
    Rebalance,
    ImpermanentLoss,
    MaxDrawdown,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub enum NotificationMethod {
    Email,
    Telegram,
    Push,
    Webhook,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct PortfolioSummary {
    pub total_value: f64,
    pub daily_change: f64,
    pub daily_change_percentage: f64,
    pub total_pnl: f64,
    pub total_pnl_percentage: f64,
    pub best_performing_position: String,
    pub worst_performing_position: String,
    pub total_fees_earned: f64,
    pub active_positions: i32,
    pub risk_score: f64,
}
