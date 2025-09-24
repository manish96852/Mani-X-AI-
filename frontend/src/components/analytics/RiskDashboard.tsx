import React from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '../ui/Card';
import { Badge } from '../ui/Badge';
import { PortfolioAnalytics } from '../../types/analytics';
import { analyticsUtils } from '../../services/api/analyticsApi';
import { AlertTriangle, Shield, TrendingUp, TrendingDown } from 'lucide-react';

interface RiskDashboardProps {
  accountAddress: string;
  analytics: PortfolioAnalytics;
}

const RiskDashboard: React.FC<RiskDashboardProps> = ({ accountAddress, analytics }) => {
  const riskMetrics = analytics.risk_metrics;
  const alerts: any[] = []; // Placeholder for risk alerts

  return (
    <div className="space-y-6">
      {/* Risk Overview */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Risk Score</p>
                <p className="text-2xl font-bold text-white">{riskMetrics.portfolio_risk_score.toFixed(0)}/100</p>
              </div>
              <AlertTriangle className={`h-8 w-8 ${analyticsUtils.getRiskLevel(riskMetrics.portfolio_risk_score).color}`} />
            </div>
            <div className="mt-2">
              <Badge variant="outline" className={`${analyticsUtils.getRiskLevel(riskMetrics.portfolio_risk_score).color} border-current`}>
                {analyticsUtils.getRiskLevel(riskMetrics.portfolio_risk_score).level} Risk
              </Badge>
            </div>
          </CardContent>
        </Card>

        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Liquidation Risk</p>
                <p className="text-2xl font-bold text-white">{analyticsUtils.formatPercentage(riskMetrics.liquidation_risk)}</p>
              </div>
              <Shield className="h-8 w-8 text-yellow-500" />
            </div>
            <div className="mt-2">
              <p className="text-sm text-gray-400">Current Leverage: {riskMetrics.current_leverage.toFixed(2)}x</p>
            </div>
          </CardContent>
        </Card>

        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Market Risk</p>
                <p className="text-2xl font-bold text-white">{analyticsUtils.formatPercentage(riskMetrics.market_risk)}</p>
              </div>
              <TrendingUp className="h-8 w-8 text-purple-500" />
            </div>
            <div className="mt-2">
              <p className="text-sm text-gray-400">VaR 95%: {analyticsUtils.formatCurrency(riskMetrics.value_at_risk_95)}</p>
            </div>
          </CardContent>
        </Card>
      </div>

      {/* Risk Alerts */}
      {alerts.length > 0 && (
        <Card className="bg-gray-800 border-gray-700">
          <CardHeader>
            <CardTitle className="text-white flex items-center">
              <AlertTriangle className="h-5 w-5 text-red-500 mr-2" />
              Risk Alerts ({alerts.length})
            </CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-3">
              {alerts.map((alert, index) => (
                <div key={index} className="flex items-start space-x-3 p-3 bg-gray-700 rounded-lg">
                  <AlertTriangle className={`h-5 w-5 mt-0.5 ${
                    alert.severity === 'high' ? 'text-red-500' : 
                    alert.severity === 'medium' ? 'text-yellow-500' : 'text-blue-500'
                  }`} />
                  <div className="flex-1">
                    <p className="font-medium text-white">{alert.title}</p>
                    <p className="text-sm text-gray-400">{alert.description}</p>
                    <p className="text-xs text-gray-500 mt-1">
                      {analyticsUtils.getTimeAgo(alert.timestamp)}
                    </p>
                  </div>
                  <Badge variant="outline" className={
                    alert.severity === 'high' ? 'text-red-500 border-red-500' : 
                    alert.severity === 'medium' ? 'text-yellow-500 border-yellow-500' : 'text-blue-500 border-blue-500'
                  }>
                    {alert.severity}
                  </Badge>
                </div>
              ))}
            </div>
          </CardContent>
        </Card>
      )}

      {/* Risk Management Settings */}
      <Card className="bg-gray-800 border-gray-700">
        <CardHeader>
          <CardTitle className="text-white">Risk Management Settings</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            <div>
              <h4 className="font-medium text-white mb-3">Stop Loss Settings</h4>
              <div className="space-y-2">
                <div className="flex justify-between">
                  <span className="text-gray-400">Global Stop Loss:</span>
                  <span className="text-white">-15%</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-400">Take Profit:</span>
                  <span className="text-white">+25%</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-400">Max Position Size:</span>
                  <span className="text-white">20%</span>
                </div>
              </div>
            </div>
            <div>
              <h4 className="font-medium text-white mb-3">Exposure Limits</h4>
              <div className="space-y-2">
                <div className="flex justify-between">
                  <span className="text-gray-400">Single Token Max:</span>
                  <span className="text-white">30%</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-400">Correlation Limit:</span>
                  <span className="text-white">0.7</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-400">Leverage Max:</span>
                  <span className="text-white">3x</span>
                </div>
              </div>
            </div>
          </div>
        </CardContent>
      </Card>
    </div>
  );
};

export default RiskDashboard;