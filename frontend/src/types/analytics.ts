// Portfolio Analytics Types
export interface PortfolioAnalytics {
  account_address: string;
  total_portfolio_value: number;
  total_pnl: number;
  total_pnl_percentage: number;
  daily_pnl: number;
  daily_pnl_percentage: number;
  positions: PositionAnalytics[];
  performance_metrics: PerformanceMetrics;
  risk_metrics: RiskMetrics;
  impermanent_loss: ImpermanentLoss;
  yield_farming_data: YieldFarmingData;
  last_updated: number;
}

export interface PositionAnalytics {
  vault_address: string;
  token_pair: string;
  current_value: number;
  initial_value: number;
  pnl: number;
  pnl_percentage: number;
  fees_earned: number;
  impermanent_loss: number;
  position_size_percentage: number;
  entry_price_token0: number;
  entry_price_token1: number;
  current_price_token0: number;
  current_price_token1: number;
  duration_days: number;
  apy: number;
}

export interface PerformanceMetrics {
  total_return: number;
  annualized_return: number;
  sharpe_ratio: number;
  max_drawdown: number;
  win_rate: number;
  profit_factor: number;
  volatility: number;
  best_day: number;
  worst_day: number;
  total_fees_earned: number;
}

export interface RiskMetrics {
  portfolio_risk_score: number; // 0-100 scale
  concentration_risk: number;
  correlation_risk: number;
  liquidity_risk: number;
  market_risk: number;
  liquidation_risk: number;
  max_exposure_per_token: number;
  current_leverage: number;
  value_at_risk_95: number;
  expected_shortfall: number;
}

export interface ImpermanentLoss {
  current_il: number;
  current_il_percentage: number;
  max_il: number;
  max_il_percentage: number;
  il_protection_active: boolean;
  breakeven_price_token0: number;
  breakeven_price_token1: number;
}

export interface YieldFarmingData {
  total_apy: number;
  fee_apy: number;
  farming_apy: number;
  compound_frequency: string;
  auto_compound_enabled: boolean;
  roi_comparison: ROIComparison[];
}

export interface ROIComparison {
  platform: string;
  token_pair: string;
  apy: number;
  tvl: number;
  risk_score: number;
}

export interface PerformanceChart {
  timeframe: string; // "1H", "1D", "7D", "30D", "1Y"
  data_points: PerformanceDataPoint[];
}

export interface PerformanceDataPoint {
  timestamp: number;
  portfolio_value: number;
  pnl: number;
  pnl_percentage: number;
  fees_earned: number;
}

// Risk Management Types
export interface RiskManagementConfig {
  account_address: string;
  stop_loss_enabled: boolean;
  take_profit_enabled: boolean;
  max_position_size: number;
  max_exposure_per_token: number;
  liquidation_threshold: number;
  auto_rebalance_enabled: boolean;
  risk_tolerance: RiskTolerance;
  notification_settings: NotificationSettings;
}

export enum RiskTolerance {
  Conservative = "Conservative",
  Moderate = "Moderate",
  Aggressive = "Aggressive",
  Custom = "Custom",
}

export interface NotificationSettings {
  email_enabled: boolean;
  telegram_enabled: boolean;
  push_enabled: boolean;
  liquidation_alerts: boolean;
  pnl_alerts: boolean;
  rebalance_alerts: boolean;
  pnl_threshold: number;
}

export interface StopLossConfig {
  vault_address: string;
  enabled: boolean;
  stop_loss_percentage: number;
  trailing_stop: boolean;
  trailing_distance: number;
}

export interface TakeProfitConfig {
  vault_address: string;
  enabled: boolean;
  take_profit_percentage: number;
  partial_take_profit: boolean;
  profit_levels: ProfitLevel[];
}

export interface ProfitLevel {
  percentage: number;
  sell_percentage: number;
}

export interface LiquidationAlert {
  vault_address: string;
  current_health_factor: number;
  liquidation_price_token0: number;
  liquidation_price_token1: number;
  time_to_liquidation: number; // hours
  severity: AlertSeverity;
}

export enum AlertSeverity {
  Low = "Low",
  Medium = "Medium",
  High = "High",
  Critical = "Critical",
}

export interface CorrelationAnalysis {
  correlations: TokenCorrelation[];
  portfolio_diversification_score: number;
  recommended_rebalancing: RebalanceRecommendation[];
}

export interface TokenCorrelation {
  token_a: string;
  token_b: string;
  correlation_coefficient: number;
  correlation_strength: CorrelationStrength;
}

export enum CorrelationStrength {
  VeryWeak = "VeryWeak",    // 0.0 - 0.2
  Weak = "Weak",            // 0.2 - 0.4
  Moderate = "Moderate",    // 0.4 - 0.6
  Strong = "Strong",        // 0.6 - 0.8
  VeryStrong = "VeryStrong", // 0.8 - 1.0
}

export interface RebalanceRecommendation {
  vault_address: string;
  current_allocation: number;
  recommended_allocation: number;
  reason: string;
  urgency: AlertSeverity;
}

// API Request/Response Types
export interface GetAnalyticsRequest {
  account_address: string;
  timeframe?: string;
  include_charts?: boolean;
}

export interface UpdateRiskConfigRequest {
  account_address: string;
  config: RiskManagementConfig;
  password?: string; // For admin operations
}

export interface ImpermanentLossRequest {
  vault_address: string;
  initial_price_token0: number;
  initial_price_token1: number;
  current_price_token0?: number;
  current_price_token1?: number;
  initial_amount_token0: number;
  initial_amount_token1: number;
}

export interface AlertSubscription {
  account_address: string;
  alert_type: AlertType;
  threshold: number;
  notification_method: NotificationMethod;
}

export enum AlertType {
  PnL = "PnL",
  Liquidation = "Liquidation",
  Rebalance = "Rebalance",
  ImpermanentLoss = "ImpermanentLoss",
  MaxDrawdown = "MaxDrawdown",
}

export enum NotificationMethod {
  Email = "Email",
  Telegram = "Telegram",
  Push = "Push",
  Webhook = "Webhook",
}

export interface PortfolioSummary {
  total_value: number;
  daily_change: number;
  daily_change_percentage: number;
  total_pnl: number;
  total_pnl_percentage: number;
  best_performing_position: string;
  worst_performing_position: string;
  total_fees_earned: number;
  active_positions: number;
  risk_score: number;
}

// Utility types for UI components
export interface ChartConfig {
  timeframe: string;
  displayName: string;
  color: string;
}

export interface MetricCard {
  title: string;
  value: string | number;
  change?: number;
  changeType?: 'positive' | 'negative' | 'neutral';
  subtitle?: string;
  icon?: string;
}

export interface RiskLevel {
  level: 'low' | 'medium' | 'high' | 'critical';
  color: string;
  description: string;
}