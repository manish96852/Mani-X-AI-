import React, { useState, useEffect } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '../ui/Card';
import { Badge } from '../ui/Badge';
import { Button } from '../ui/Button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '../ui/Tabs';
import { analyticsApi, analyticsUtils } from '../../services/api/analyticsApi';
import { PortfolioAnalytics, PortfolioSummary, PerformanceChart } from '../../types/analytics';
import PerformanceChartComponent from './PerformanceChart';
import RiskDashboard from './RiskDashboard';
import ImpermanentLossCalculator from './ImpermanentLossCalculator';
import YieldFarmingComparison from './YieldFarmingComparison';
import { TrendingUp, TrendingDown, DollarSign, Percent, AlertTriangle, Activity } from 'lucide-react';

interface AnalyticsDashboardProps {
  accountAddress: string;
}

const AnalyticsDashboard: React.FC<AnalyticsDashboardProps> = ({ accountAddress }) => {
  const [analytics, setAnalytics] = useState<PortfolioAnalytics | null>(null);
  const [summary, setSummary] = useState<PortfolioSummary | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [refreshInterval, setRefreshInterval] = useState<NodeJS.Timeout | null>(null);

  const fetchAnalytics = async () => {
    if (!analyticsUtils.isValidAccountAddress(accountAddress)) {
      setError('Invalid account address');
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const [analyticsData, summaryData] = await Promise.all([
        analyticsApi.getPortfolioAnalytics({
          account_address: accountAddress,
          timeframe: '30D',
          include_charts: true,
        }),
        analyticsApi.getPortfolioSummary(accountAddress),
      ]);

      setAnalytics(analyticsData);
      setSummary(summaryData);
    } catch (err) {
      console.error('Failed to fetch analytics:', err);
      setError('Failed to load portfolio analytics. Please try again.');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (accountAddress) {
      fetchAnalytics();

      // Set up auto-refresh every 30 seconds
      const interval = setInterval(fetchAnalytics, 30000);
      setRefreshInterval(interval);

      return () => {
        if (interval) clearInterval(interval);
      };
    }
  }, [accountAddress]);

  const handleRefresh = () => {
    fetchAnalytics();
  };

  if (loading && !analytics) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-green-500"></div>
        <span className="ml-2 text-gray-400">Loading analytics...</span>
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="text-center">
          <AlertTriangle className="h-12 w-12 text-red-500 mx-auto mb-4" />
          <p className="text-red-400 mb-4">{error}</p>
          <Button onClick={handleRefresh} variant="outline">
            Try Again
          </Button>
        </div>
      </div>
    );
  }

  if (!analytics || !summary) {
    return (
      <div className="text-center py-8">
        <p className="text-gray-400">No analytics data available</p>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex justify-between items-center">
        <div>
          <h1 className="text-3xl font-bold text-white mb-2">Portfolio Analytics</h1>
          <p className="text-gray-400">
            Last updated: {analyticsUtils.getTimeAgo(analytics.last_updated)}
          </p>
        </div>
        <Button onClick={handleRefresh} disabled={loading} className="bg-green-600 hover:bg-green-700">
          {loading ? 'Refreshing...' : 'Refresh'}
        </Button>
      </div>

      {/* Portfolio Summary Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Total Value</p>
                <p className="text-2xl font-bold text-white">
                  {analyticsUtils.formatCurrency(summary.total_value)}
                </p>
              </div>
              <DollarSign className="h-8 w-8 text-green-500" />
            </div>
            <div className="mt-2 flex items-center">
              {summary.daily_change_percentage >= 0 ? (
                <TrendingUp className="h-4 w-4 text-green-500 mr-1" />
              ) : (
                <TrendingDown className="h-4 w-4 text-red-500 mr-1" />
              )}
              <span className={`text-sm ${analyticsUtils.getPnLColor(summary.daily_change_percentage)}`}>
                {analyticsUtils.formatPercentage(Math.abs(summary.daily_change_percentage))} today
              </span>
            </div>
          </CardContent>
        </Card>

        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Total P&L</p>
                <p className={`text-2xl font-bold ${analyticsUtils.getPnLColor(summary.total_pnl)}`}>
                  {summary.total_pnl >= 0 ? '+' : ''}{analyticsUtils.formatCurrency(summary.total_pnl)}
                </p>
              </div>
              <Percent className="h-8 w-8 text-blue-500" />
            </div>
            <div className="mt-2">
              <span className={`text-sm ${analyticsUtils.getPnLColor(summary.total_pnl_percentage)}`}>
                {summary.total_pnl_percentage >= 0 ? '+' : ''}{analyticsUtils.formatPercentage(summary.total_pnl_percentage)}
              </span>
            </div>
          </CardContent>
        </Card>

        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Risk Score</p>
                <p className="text-2xl font-bold text-white">{summary.risk_score.toFixed(0)}/100</p>
              </div>
              <AlertTriangle className={`h-8 w-8 ${analyticsUtils.getRiskLevel(summary.risk_score).color}`} />
            </div>
            <div className="mt-2">
              <Badge 
                variant="outline" 
                className={`${analyticsUtils.getRiskLevel(summary.risk_score).color} border-current`}
              >
                {analyticsUtils.getRiskLevel(summary.risk_score).level} Risk
              </Badge>
            </div>
          </CardContent>
        </Card>

        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Fees Earned</p>
                <p className="text-2xl font-bold text-green-500">
                  {analyticsUtils.formatCurrency(summary.total_fees_earned)}
                </p>
              </div>
              <Activity className="h-8 w-8 text-purple-500" />
            </div>
            <div className="mt-2">
              <span className="text-sm text-gray-400">{summary.active_positions} active positions</span>
            </div>
          </CardContent>
        </Card>
      </div>

      {/* Main Content Tabs */}
      <Tabs defaultValue="overview" className="space-y-6">
        <TabsList className="grid w-full grid-cols-5 bg-gray-800">
          <TabsTrigger value="overview">Overview</TabsTrigger>
          <TabsTrigger value="performance">Performance</TabsTrigger>
          <TabsTrigger value="risk">Risk Management</TabsTrigger>
          <TabsTrigger value="impermanent-loss">IL Calculator</TabsTrigger>
          <TabsTrigger value="yield-farming">Yield Comparison</TabsTrigger>
        </TabsList>

        <TabsContent value="overview" className="space-y-6">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            {/* Performance Chart */}
            <Card className="bg-gray-800 border-gray-700">
              <CardHeader>
                <CardTitle className="text-white">Performance Chart</CardTitle>
              </CardHeader>
              <CardContent>
                <PerformanceChartComponent 
                  accountAddress={accountAddress} 
                  initialTimeframe="30D"
                />
              </CardContent>
            </Card>

            {/* Position Breakdown */}
            <Card className="bg-gray-800 border-gray-700">
              <CardHeader>
                <CardTitle className="text-white">Position Breakdown</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="space-y-4">
                  {analytics.positions.map((position, index) => (
                    <div key={index} className="flex items-center justify-between p-4 bg-gray-700 rounded-lg">
                      <div>
                        <p className="font-medium text-white">{position.token_pair}</p>
                        <p className="text-sm text-gray-400">
                          {analyticsUtils.formatCurrency(position.current_value)}
                        </p>
                      </div>
                      <div className="text-right">
                        <p className={`font-medium ${analyticsUtils.getPnLColor(position.pnl)}`}>
                          {position.pnl >= 0 ? '+' : ''}{analyticsUtils.formatPercentage(position.pnl_percentage)}
                        </p>
                        <p className="text-sm text-gray-400">{analyticsUtils.formatAPY(position.apy)}</p>
                      </div>
                    </div>
                  ))}
                </div>
              </CardContent>
            </Card>
          </div>

          {/* Performance Metrics */}
          <Card className="bg-gray-800 border-gray-700">
            <CardHeader>
              <CardTitle className="text-white">Performance Metrics</CardTitle>
            </CardHeader>
            <CardContent>
              <div className="grid grid-cols-2 md:grid-cols-5 gap-6">
                <div className="text-center">
                  <p className="text-2xl font-bold text-white">
                    {analyticsUtils.formatPercentage(analytics.performance_metrics.total_return)}
                  </p>
                  <p className="text-sm text-gray-400">Total Return</p>
                </div>
                <div className="text-center">
                  <p className="text-2xl font-bold text-green-500">
                    {analytics.performance_metrics.sharpe_ratio.toFixed(2)}
                  </p>
                  <p className="text-sm text-gray-400">Sharpe Ratio</p>
                </div>
                <div className="text-center">
                  <p className="text-2xl font-bold text-red-500">
                    {analyticsUtils.formatPercentage(Math.abs(analytics.performance_metrics.max_drawdown))}
                  </p>
                  <p className="text-sm text-gray-400">Max Drawdown</p>
                </div>
                <div className="text-center">
                  <p className="text-2xl font-bold text-blue-500">
                    {analyticsUtils.formatPercentage(analytics.performance_metrics.win_rate)}
                  </p>
                  <p className="text-sm text-gray-400">Win Rate</p>
                </div>
                <div className="text-center">
                  <p className="text-2xl font-bold text-purple-500">
                    {analyticsUtils.formatPercentage(analytics.performance_metrics.volatility)}
                  </p>
                  <p className="text-sm text-gray-400">Volatility</p>
                </div>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="performance">
          <PerformanceChartComponent 
            accountAddress={accountAddress} 
            initialTimeframe="30D" 
            fullView={true}
          />
        </TabsContent>

        <TabsContent value="risk">
          <RiskDashboard accountAddress={accountAddress} analytics={analytics} />
        </TabsContent>

        <TabsContent value="impermanent-loss">
          <ImpermanentLossCalculator />
        </TabsContent>

        <TabsContent value="yield-farming">
          <YieldFarmingComparison yieldData={analytics.yield_farming_data} />
        </TabsContent>
      </Tabs>
    </div>
  );
};

export default AnalyticsDashboard;