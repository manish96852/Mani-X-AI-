import React, { useState } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '../ui/Card';
import { Badge } from '../ui/Badge';
import { Button } from '../ui/Button';
import { YieldFarmingData, ROIComparison } from '../../types/analytics';
import { analyticsUtils } from '../../services/api/analyticsApi';
import { TrendingUp, TrendingDown, DollarSign, Shield, ExternalLink } from 'lucide-react';

interface YieldFarmingComparisonProps {
  yieldData: YieldFarmingData;
}

const YieldFarmingComparison: React.FC<YieldFarmingComparisonProps> = ({ yieldData }) => {
  const [sortBy, setSortBy] = useState<'apy' | 'tvl' | 'risk_score'>('apy');
  const [filterRisk, setFilterRisk] = useState<'all' | 'low' | 'medium' | 'high'>('all');

  const getRiskCategory = (riskScore: number): 'low' | 'medium' | 'high' => {
    if (riskScore <= 30) return 'low';
    if (riskScore <= 70) return 'medium';
    return 'high';
  };

  const filteredAndSortedData = yieldData.roi_comparison
    .filter((item: ROIComparison) => {
      if (filterRisk === 'all') return true;
      return getRiskCategory(item.risk_score) === filterRisk;
    })
    .sort((a: ROIComparison, b: ROIComparison) => {
      switch (sortBy) {
        case 'apy':
          return b.apy - a.apy;
        case 'tvl':
          return b.tvl - a.tvl;
        case 'risk_score':
          return a.risk_score - b.risk_score;
        default:
          return 0;
      }
    });

  return (
    <div className="space-y-6">
      {/* Summary Cards */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Best APY</p>
                <p className="text-2xl font-bold text-green-500">
                  {analyticsUtils.formatAPY(Math.max(...yieldData.roi_comparison.map(r => r.apy)))}
                </p>
              </div>
              <TrendingUp className="h-8 w-8 text-green-500" />
            </div>
            <p className="text-xs text-gray-500 mt-2">Best available</p>
          </CardContent>
        </Card>

        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Avg APY</p>
                <p className="text-2xl font-bold text-white">
                  {analyticsUtils.formatAPY(yieldData.total_apy)}
                </p>
              </div>
              <DollarSign className="h-8 w-8 text-blue-500" />
            </div>
            <p className="text-xs text-gray-500 mt-2">Across all platforms</p>
          </CardContent>
        </Card>

        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Total TVL</p>
                <p className="text-2xl font-bold text-white">
                  {analyticsUtils.formatCurrency(yieldData.roi_comparison.reduce((sum, r) => sum + r.tvl, 0))}
                </p>
              </div>
              <Shield className="h-8 w-8 text-purple-500" />
            </div>
            <p className="text-xs text-gray-500 mt-2">Monitored platforms</p>
          </CardContent>
        </Card>

        <Card className="bg-gray-800 border-gray-700">
          <CardContent className="p-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-gray-400">Platforms</p>
                <p className="text-2xl font-bold text-white">
                  {yieldData.roi_comparison.length}
                </p>
              </div>
              <ExternalLink className="h-8 w-8 text-yellow-500" />
            </div>
            <p className="text-xs text-gray-500 mt-2">Available options</p>
          </CardContent>
        </Card>
      </div>

      {/* Filters and Sorting */}
      <Card className="bg-gray-800 border-gray-700">
        <CardContent className="p-6">
          <div className="flex flex-wrap gap-4 items-center">
            <div className="flex items-center space-x-2">
              <span className="text-gray-400 text-sm">Sort by:</span>
              <div className="flex space-x-1">
                {(['apy', 'tvl', 'risk_score'] as const).map((option) => (
                  <Button
                    key={option}
                    onClick={() => setSortBy(option)}
                    variant={sortBy === option ? 'primary' : 'outline'}
                    size="sm"
                  >
                    {option === 'apy' ? 'APY' : option === 'tvl' ? 'TVL' : 'Risk'}
                  </Button>
                ))}
              </div>
            </div>

            <div className="flex items-center space-x-2">
              <span className="text-gray-400 text-sm">Filter by risk:</span>
              <div className="flex space-x-1">
                {(['all', 'low', 'medium', 'high'] as const).map((risk) => (
                  <Button
                    key={risk}
                    onClick={() => setFilterRisk(risk)}
                    variant={filterRisk === risk ? 'primary' : 'outline'}
                    size="sm"
                  >
                    {risk.charAt(0).toUpperCase() + risk.slice(1)}
                  </Button>
                ))}
              </div>
            </div>
          </div>
        </CardContent>
      </Card>

      {/* Comparison Table */}
      <Card className="bg-gray-800 border-gray-700">
        <CardHeader>
          <CardTitle className="text-white">Yield Farming Opportunities</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="space-y-4">
            {filteredAndSortedData.map((item: ROIComparison, index: number) => (
              <div key={index} className="bg-gray-700 p-4 rounded-lg">
                <div className="grid grid-cols-1 md:grid-cols-5 gap-4 items-center">
                  <div>
                    <p className="font-medium text-white">{item.platform}</p>
                    <p className="text-sm text-gray-400">{item.token_pair}</p>
                  </div>

                  <div className="text-center">
                    <p className="text-lg font-bold text-green-500">
                      {analyticsUtils.formatAPY(item.apy)}
                    </p>
                    <p className="text-xs text-gray-400">APY</p>
                  </div>

                  <div className="text-center">
                    <p className="text-lg font-bold text-white">
                      {analyticsUtils.formatCurrency(item.tvl)}
                    </p>
                    <p className="text-xs text-gray-400">TVL</p>
                  </div>

                  <div className="text-center">
                    <Badge 
                      variant="outline" 
                      className={
                        getRiskCategory(item.risk_score) === 'low' ? 'text-green-500 border-green-500' :
                        getRiskCategory(item.risk_score) === 'medium' ? 'text-yellow-500 border-yellow-500' :
                        'text-red-500 border-red-500'
                      }
                    >
                      {getRiskCategory(item.risk_score).toUpperCase()} ({item.risk_score}/100)
                    </Badge>
                  </div>

                  <div className="flex justify-end">
                    <Button variant="outline" size="sm">
                      View Details
                    </Button>
                  </div>
                </div>
              </div>
            ))}
          </div>

          {filteredAndSortedData.length === 0 && (
            <div className="text-center py-8">
              <p className="text-gray-400">No yield farming opportunities match your filters</p>
            </div>
          )}
        </CardContent>
      </Card>

      {/* Additional Information */}
      <Card className="bg-gray-800 border-gray-700">
        <CardHeader>
          <CardTitle className="text-white">How to Choose Yield Farming Strategies</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
            <div>
              <h4 className="font-medium text-green-500 mb-2">High APY Strategies</h4>
              <p className="text-sm text-gray-300">
                Focus on maximum returns but consider higher risks and potential impermanent loss.
              </p>
            </div>
            <div>
              <h4 className="font-medium text-blue-500 mb-2">Balanced Approach</h4>
              <p className="text-sm text-gray-300">
                Moderate APY with reasonable risk levels and established platforms.
              </p>
            </div>
            <div>
              <h4 className="font-medium text-purple-500 mb-2">Conservative</h4>
              <p className="text-sm text-gray-300">
                Lower but stable returns with minimal risk and high TVL platforms.
              </p>
            </div>
          </div>
        </CardContent>
      </Card>
    </div>
  );
};

export default YieldFarmingComparison;