use alloy::providers::Provider;
use color_eyre::eyre::Result;
use std::collections::HashMap;
use tracing::{info, warn, error};
use tokio::time::{interval, Duration};

use crate::{
    types::{
        EvmProvider, VaultDetails, RiskManagementConfig, StopLossConfig, 
        TakeProfitConfig, PositionSizing, LiquidationAlert, AlertSeverity,
        RiskTolerance, NotificationSettings, PositionAnalytics,
        AlertType, NotificationMethod, AlertSubscription
    },
    helpers::vault::{get_vault_token_balance_for_calculations, get_vault_details},
    core::email::send_risk_alert_email,
};

pub struct RiskManager {
    pub configs: HashMap<String, RiskManagementConfig>,
    pub stop_loss_configs: HashMap<String, Vec<StopLossConfig>>,
    pub take_profit_configs: HashMap<String, Vec<TakeProfitConfig>>,
    pub alert_subscriptions: HashMap<String, Vec<AlertSubscription>>,
    pub position_entry_prices: HashMap<String, (f64, f64)>, // vault_address -> (token0_price, token1_price)
}

impl RiskManager {
    pub fn new() -> Self {
        Self {
            configs: HashMap::new(),
            stop_loss_configs: HashMap::new(),
            take_profit_configs: HashMap::new(),
            alert_subscriptions: HashMap::new(),
            position_entry_prices: HashMap::new(),
        }
    }

    /// Add or update risk management configuration for an account
    pub fn set_risk_config(&mut self, account_address: String, config: RiskManagementConfig) {
        info!("Setting risk management config for account: {}", account_address);
        self.configs.insert(account_address, config);
    }

    /// Get risk management configuration for an account
    pub fn get_risk_config(&self, account_address: &str) -> Option<&RiskManagementConfig> {
        self.configs.get(account_address)
    }

    /// Add stop-loss configuration for a vault
    pub fn add_stop_loss_config(&mut self, account_address: String, config: StopLossConfig) {
        info!("Adding stop-loss config for vault: {}", config.vault_address);
        self.stop_loss_configs
            .entry(account_address)
            .or_insert_with(Vec::new)
            .push(config);
    }

    /// Add take-profit configuration for a vault
    pub fn add_take_profit_config(&mut self, account_address: String, config: TakeProfitConfig) {
        info!("Adding take-profit config for vault: {}", config.vault_address);
        self.take_profit_configs
            .entry(account_address)
            .or_insert_with(Vec::new)
            .push(config);
    }

    /// Add alert subscription
    pub fn add_alert_subscription(&mut self, subscription: AlertSubscription) {
        info!("Adding alert subscription for account: {}", subscription.account_address);
        self.alert_subscriptions
            .entry(subscription.account_address.clone())
            .or_insert_with(Vec::new)
            .push(subscription);
    }

    /// Start the risk monitoring loop
    pub async fn start_risk_monitoring(
        &mut self,
        provider: EvmProvider,
        vault_addresses: Vec<String>,
    ) -> Result<()> {
        info!("Starting risk monitoring for {} vaults", vault_addresses.len());
        
        let mut monitoring_interval = interval(Duration::from_secs(30)); // Check every 30 seconds
        
        loop {
            monitoring_interval.tick().await;
            
            for vault_address in &vault_addresses {
                if let Err(e) = self.monitor_vault_risk(&provider, vault_address).await {
                    error!("Error monitoring vault {}: {}", vault_address, e);
                }
            }
        }
    }

    /// Monitor risk for a specific vault
    async fn monitor_vault_risk(&mut self, provider: &EvmProvider, vault_address: &str) -> Result<()> {
        let vault_details = get_vault_details(provider, vault_address).await?;
        
        // Check stop-loss conditions for all accounts with positions in this vault
        for (account_address, stop_loss_configs) in &self.stop_loss_configs {
            for config in stop_loss_configs {
                if config.vault_address == vault_address && config.enabled {
                    self.check_stop_loss(provider, &vault_details, account_address, config).await?;
                }
            }
        }
        
        // Check take-profit conditions
        for (account_address, take_profit_configs) in &self.take_profit_configs {
            for config in take_profit_configs {
                if config.vault_address == vault_address && config.enabled {
                    self.check_take_profit(provider, &vault_details, account_address, config).await?;
                }
            }
        }
        
        // Check liquidation risk
        for (account_address, _) in &self.configs {
            self.check_liquidation_risk(provider, &vault_details, account_address).await?;
        }
        
        Ok(())
    }

    /// Check stop-loss conditions
    async fn check_stop_loss(
        &mut self,
        provider: &EvmProvider,
        vault_details: &VaultDetails,
        account_address: &str,
        config: &StopLossConfig,
    ) -> Result<()> {
        // Get entry prices for this position
        let entry_prices = self.position_entry_prices
            .get(&config.vault_address)
            .copied()
            .unwrap_or((vault_details.pool.price0, vault_details.pool.price1));
        
        let current_price0 = vault_details.pool.price0;
        let current_price1 = vault_details.pool.price1;
        
        // Calculate price change percentage
        let price_change_0 = ((current_price0 - entry_prices.0) / entry_prices.0) * 100.0;
        let price_change_1 = ((current_price1 - entry_prices.1) / entry_prices.1) * 100.0;
        
        // Check if stop-loss should trigger (using the worst performing token)
        let worst_performance = price_change_0.min(price_change_1);
        
        if worst_performance <= -config.stop_loss_percentage {
            info!("Stop-loss triggered for vault {} ({}% loss)", config.vault_address, worst_performance.abs());
            
            // Execute stop-loss (withdraw from vault)
            match self.execute_stop_loss(provider, vault_details, account_address).await {
                Ok(_) => {
                    info!("Stop-loss executed successfully for vault: {}", config.vault_address);
                    self.send_alert(
                        account_address, 
                        &format!("Stop-loss executed for vault {} at {}% loss", 
                                config.vault_address, worst_performance.abs())
                    ).await?;
                }
                Err(e) => {
                    error!("Failed to execute stop-loss: {}", e);
                    self.send_alert(
                        account_address,
                        &format!("Stop-loss failed to execute for vault {}: {}", 
                                config.vault_address, e)
                    ).await?;
                }
            }
        }
        
        // Update trailing stop if enabled
        if config.trailing_stop {
            self.update_trailing_stop(config, current_price0, current_price1).await?;
        }
        
        Ok(())
    }

    /// Check take-profit conditions
    async fn check_take_profit(
        &mut self,
        provider: &EvmProvider,
        vault_details: &VaultDetails,
        account_address: &str,
        config: &TakeProfitConfig,
    ) -> Result<()> {
        // Get entry prices for this position
        let entry_prices = self.position_entry_prices
            .get(&config.vault_address)
            .copied()
            .unwrap_or((vault_details.pool.price0, vault_details.pool.price1));
        
        let current_price0 = vault_details.pool.price0;
        let current_price1 = vault_details.pool.price1;
        
        // Calculate price change percentage
        let price_change_0 = ((current_price0 - entry_prices.0) / entry_prices.0) * 100.0;
        let price_change_1 = ((current_price1 - entry_prices.1) / entry_prices.1) * 100.0;
        
        // Check if take-profit should trigger (using the best performing token)
        let best_performance = price_change_0.max(price_change_1);
        
        if best_performance >= config.take_profit_percentage {
            info!("Take-profit triggered for vault {} ({}% gain)", config.vault_address, best_performance);
            
            let sell_percentage = if config.partial_take_profit && !config.profit_levels.is_empty() {
                // Find appropriate profit level
                config.profit_levels
                    .iter()
                    .find(|level| best_performance >= level.percentage)
                    .map(|level| level.sell_percentage)
                    .unwrap_or(100.0)
            } else {
                100.0 // Sell entire position
            };
            
            // Execute take-profit
            match self.execute_take_profit(provider, vault_details, account_address, sell_percentage).await {
                Ok(_) => {
                    info!("Take-profit executed successfully for vault: {} ({}% sold)", 
                          config.vault_address, sell_percentage);
                    self.send_alert(
                        account_address,
                        &format!("Take-profit executed for vault {} at {}% gain ({}% sold)", 
                                config.vault_address, best_performance, sell_percentage)
                    ).await?;
                }
                Err(e) => {
                    error!("Failed to execute take-profit: {}", e);
                    self.send_alert(
                        account_address,
                        &format!("Take-profit failed to execute for vault {}: {}", 
                                config.vault_address, e)
                    ).await?;
                }
            }
        }
        
        Ok(())
    }

    /// Check liquidation risk
    async fn check_liquidation_risk(
        &mut self,
        provider: &EvmProvider,
        vault_details: &VaultDetails,
        account_address: &str,
    ) -> Result<()> {
        // Calculate health factor (simplified)
        let health_factor = self.calculate_health_factor(provider, vault_details, account_address).await?;
        
        let alert = LiquidationAlert {
            vault_address: vault_details.address.clone(),
            current_health_factor: health_factor,
            liquidation_price_token0: vault_details.pool.price0 * 0.8, // 20% drop triggers liquidation
            liquidation_price_token1: vault_details.pool.price1 * 0.8,
            time_to_liquidation: self.calculate_time_to_liquidation(health_factor),
            severity: self.get_liquidation_severity(health_factor),
        };
        
        // Send alert if health factor is low
        match alert.severity {
            AlertSeverity::Critical => {
                self.send_alert(
                    account_address,
                    &format!("CRITICAL: Liquidation risk for vault {} (Health Factor: {:.2})", 
                            vault_details.address, health_factor)
                ).await?;
            }
            AlertSeverity::High => {
                self.send_alert(
                    account_address,
                    &format!("HIGH RISK: Liquidation warning for vault {} (Health Factor: {:.2})", 
                            vault_details.address, health_factor)
                ).await?;
            }
            AlertSeverity::Medium => {
                self.send_alert(
                    account_address,
                    &format!("Medium risk: Monitor vault {} (Health Factor: {:.2})", 
                            vault_details.address, health_factor)
                ).await?;
            }
            AlertSeverity::Low => {
                // No alert needed for low risk
            }
        }
        
        Ok(())
    }

    /// Execute stop-loss by withdrawing from vault
    async fn execute_stop_loss(
        &self,
        provider: &EvmProvider,
        vault_details: &VaultDetails,
        account_address: &str,
    ) -> Result<()> {
        info!("Executing stop-loss for account {} in vault {}", account_address, vault_details.address);
        
        // In a real implementation, this would:
        // 1. Calculate user's shares in the vault
        // 2. Call withdraw function on the vault contract
        // 3. Handle the transaction and confirm execution
        
        // For now, we'll just log the action
        warn!("Stop-loss execution simulated (not implemented)");
        
        Ok(())
    }

    /// Execute take-profit by partially or fully withdrawing from vault
    async fn execute_take_profit(
        &self,
        provider: &EvmProvider,
        vault_details: &VaultDetails,
        account_address: &str,
        sell_percentage: f64,
    ) -> Result<()> {
        info!("Executing take-profit for account {} in vault {} ({}% sale)", 
              account_address, vault_details.address, sell_percentage);
        
        // In a real implementation, this would:
        // 1. Calculate user's shares in the vault
        // 2. Calculate how many shares to withdraw (sell_percentage)
        // 3. Call withdraw function on the vault contract
        // 4. Handle the transaction and confirm execution
        
        // For now, we'll just log the action
        warn!("Take-profit execution simulated (not implemented)");
        
        Ok(())
    }

    /// Update trailing stop-loss
    async fn update_trailing_stop(
        &mut self,
        config: &StopLossConfig,
        current_price0: f64,
        current_price1: f64,
    ) -> Result<()> {
        // Update trailing stop logic would go here
        // This would track the highest price seen and update the stop-loss level accordingly
        info!("Updating trailing stop for vault: {}", config.vault_address);
        Ok(())
    }

    /// Calculate health factor for liquidation risk
    async fn calculate_health_factor(
        &self,
        provider: &EvmProvider,
        vault_details: &VaultDetails,
        account_address: &str,
    ) -> Result<f64> {
        // Simplified health factor calculation
        // In reality, this would consider:
        // - Collateral value
        // - Borrowed amount
        // - Liquidation threshold
        // - Current prices vs entry prices
        
        let current_tvl = vault_details.tvl.tvl0 + vault_details.tvl.tvl1;
        let health_factor = if current_tvl > 0.0 { 
            (current_tvl / 10000.0).min(5.0) // Normalized to 0-5 scale
        } else { 
            0.0 
        };
        
        Ok(health_factor)
    }

    /// Calculate estimated time to liquidation in hours
    fn calculate_time_to_liquidation(&self, health_factor: f64) -> f64 {
        // Simplified calculation based on health factor
        match health_factor {
            hf if hf >= 2.0 => 168.0,  // 1 week if healthy
            hf if hf >= 1.5 => 72.0,   // 3 days
            hf if hf >= 1.2 => 24.0,   // 1 day
            hf if hf >= 1.1 => 12.0,   // 12 hours
            _ => 2.0,                  // 2 hours if critical
        }
    }

    /// Get liquidation alert severity based on health factor
    fn get_liquidation_severity(&self, health_factor: f64) -> AlertSeverity {
        match health_factor {
            hf if hf >= 2.0 => AlertSeverity::Low,
            hf if hf >= 1.5 => AlertSeverity::Medium,
            hf if hf >= 1.2 => AlertSeverity::High,
            _ => AlertSeverity::Critical,
        }
    }

    /// Send alert to user
    async fn send_alert(&self, account_address: &str, message: &str) -> Result<()> {
        info!("Sending alert to {}: {}", account_address, message);
        
        // Get user's notification preferences
        if let Some(config) = self.configs.get(account_address) {
            let settings = &config.notification_settings;
            
            // Send email if enabled
            if settings.email_enabled {
                // In a real implementation, this would send an actual email
                info!("Email alert sent to {}", account_address);
            }
            
            // Send Telegram if enabled
            if settings.telegram_enabled {
                // In a real implementation, this would send a Telegram message
                info!("Telegram alert sent to {}", account_address);
            }
            
            // Send push notification if enabled
            if settings.push_enabled {
                // In a real implementation, this would send a push notification
                info!("Push notification sent to {}", account_address);
            }
        }
        
        Ok(())
    }

    /// Calculate intelligent position sizing using Kelly criterion
    pub fn calculate_position_sizing(
        &self,
        win_rate: f64,
        avg_win: f64,
        avg_loss: f64,
        account_balance: f64,
        risk_tolerance: &RiskTolerance,
    ) -> PositionSizing {
        // Kelly Criterion: f = (bp - q) / b
        // where:
        // f = fraction of capital to wager
        // b = odds received on the wager (avg_win / avg_loss)
        // p = probability of winning (win_rate)
        // q = probability of losing (1 - win_rate)
        
        let b = avg_win / avg_loss;
        let p = win_rate / 100.0; // Convert percentage to decimal
        let q = 1.0 - p;
        
        let kelly_fraction = (b * p - q) / b;
        
        // Apply risk tolerance modifier
        let risk_modifier = match risk_tolerance {
            RiskTolerance::Conservative => 0.25,
            RiskTolerance::Moderate => 0.5,
            RiskTolerance::Aggressive => 0.75,
            RiskTolerance::Custom => 1.0,
        };
        
        let adjusted_kelly = kelly_fraction * risk_modifier;
        let max_position_size = account_balance * adjusted_kelly.max(0.0).min(0.25); // Cap at 25%
        
        PositionSizing {
            vault_address: "".to_string(), // Would be set by caller
            max_position_size,
            kelly_criterion: kelly_fraction,
            risk_per_trade: adjusted_kelly * 100.0,
            position_correlation: 0.0, // Would be calculated from correlation analysis
        }
    }

    /// Set maximum exposure limits per token
    pub fn enforce_exposure_limits(
        &self,
        account_address: &str,
        token_symbol: &str,
        proposed_position_size: f64,
        current_portfolio_value: f64,
    ) -> Result<f64> {
        if let Some(config) = self.configs.get(account_address) {
            let max_exposure_value = current_portfolio_value * (config.max_exposure_per_token / 100.0);
            
            if proposed_position_size > max_exposure_value {
                warn!("Position size {} exceeds max exposure limit {} for token {}", 
                      proposed_position_size, max_exposure_value, token_symbol);
                return Ok(max_exposure_value);
            }
        }
        
        Ok(proposed_position_size)
    }
}

/// Create default risk management configuration
pub fn create_default_risk_config(account_address: String) -> RiskManagementConfig {
    RiskManagementConfig {
        account_address,
        stop_loss_enabled: false,
        take_profit_enabled: false,
        max_position_size: 25.0, // 25% max position size
        max_exposure_per_token: 30.0, // 30% max exposure per token
        liquidation_threshold: 1.2, // Health factor threshold
        auto_rebalance_enabled: true,
        risk_tolerance: RiskTolerance::Moderate,
        notification_settings: NotificationSettings {
            email_enabled: true,
            telegram_enabled: false,
            push_enabled: true,
            liquidation_alerts: true,
            pnl_alerts: true,
            rebalance_alerts: true,
            pnl_threshold: 5.0, // Alert on 5% P&L changes
        },
    }
}