import React, { useState, useEffect } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '../ui/Card';
import { Button } from '../ui/Button';
import { analyticsApi, analyticsUtils } from '../../services/api/analyticsApi';
import { PerformanceChart } from '../../types/analytics';

interface PerformanceChartProps {
  accountAddress: string;
  initialTimeframe?: string;
  fullView?: boolean;
}

const PerformanceChartComponent: React.FC<PerformanceChartProps> = ({ 
  accountAddress, 
  initialTimeframe = '30D',
  fullView = false 
}) => {
  const [chartData, setChartData] = useState<PerformanceChart | null>(null);
  const [timeframe, setTimeframe] = useState(initialTimeframe);
  const [loading, setLoading] = useState(false);

  const fetchChartData = async () => {
    setLoading(true);
    try {
      const data = await analyticsApi.getPerformanceChart(accountAddress, timeframe);
      setChartData(data);
    } catch (error) {
      console.error('Failed to fetch chart data:', error);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchChartData();
  }, [accountAddress, timeframe]);

  const timeframes = ['1D', '7D', '30D', '90D', '1Y'];

  return (
    <Card className={fullView ? 'bg-gray-800 border-gray-700' : ''}>
      {fullView && (
        <CardHeader>
          <CardTitle className="text-white">Portfolio Performance</CardTitle>
        </CardHeader>
      )}
      <CardContent className={fullView ? 'p-6' : ''}>
        <div className="space-y-4">
          <div className="flex space-x-2">
            {timeframes.map((tf) => (
              <Button
                key={tf}
                onClick={() => setTimeframe(tf)}
                variant={timeframe === tf ? 'primary' : 'outline'}
                size="sm"
              >
                {tf}
              </Button>
            ))}
          </div>
          
          <div className="h-64 bg-gray-700 rounded-lg flex items-center justify-center">
            {loading ? (
              <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-green-500"></div>
            ) : (
              <div className="text-center">
                <p className="text-gray-400 mb-2">Performance Chart</p>
                <p className="text-sm text-gray-500">Chart visualization coming soon</p>
              </div>
            )}
          </div>
        </div>
      </CardContent>
    </Card>
  );
};

export default PerformanceChartComponent;