import React, { useState } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '../ui/Card';
import { Button } from '../ui/Button';
import { analyticsApi, analyticsUtils } from '../../services/api/analyticsApi';
import { ImpermanentLoss } from '../../types/analytics';
import { Calculator, TrendingDown, Info } from 'lucide-react';

const ImpermanentLossCalculator: React.FC = () => {
  const [token0Symbol, setToken0Symbol] = useState('ETH');
  const [token1Symbol, setToken1Symbol] = useState('USDC');
  const [initialPrice0, setInitialPrice0] = useState('2000');
  const [initialPrice1, setInitialPrice1] = useState('1');
  const [currentPrice0, setCurrentPrice0] = useState('2400');
  const [currentPrice1, setCurrentPrice1] = useState('1');
  const [liquidityAmount, setLiquidityAmount] = useState('10000');
  const [ilData, setIlData] = useState<ImpermanentLoss | null>(null);
  const [loading, setLoading] = useState(false);

  const calculateIL = async () => {
    setLoading(true);
    try {
      const data = await analyticsApi.calculateImpermanentLoss({
        vault_address: '0x0000000000000000000000000000000000000000', // Placeholder
        initial_price_token0: parseFloat(initialPrice0),
        initial_price_token1: parseFloat(initialPrice1),
        current_price_token0: parseFloat(currentPrice0),
        current_price_token1: parseFloat(currentPrice1),
        initial_amount_token0: parseFloat(liquidityAmount) / 2,
        initial_amount_token1: parseFloat(liquidityAmount) / 2,
      });
      setIlData(data);
    } catch (error) {
      console.error('Failed to calculate IL:', error);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="space-y-6">
      <Card className="bg-gray-800 border-gray-700">
        <CardHeader>
          <CardTitle className="text-white flex items-center">
            <Calculator className="h-5 w-5 mr-2" />
            Impermanent Loss Calculator
          </CardTitle>
        </CardHeader>
        <CardContent>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            {/* Input Form */}
            <div className="space-y-4">
              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label className="block text-sm font-medium text-gray-400 mb-2">
                    Token 0 Symbol
                  </label>
                  <input
                    type="text"
                    value={token0Symbol}
                    onChange={(e) => setToken0Symbol(e.target.value)}
                    className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-md text-white"
                    placeholder="ETH"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-gray-400 mb-2">
                    Token 1 Symbol
                  </label>
                  <input
                    type="text"
                    value={token1Symbol}
                    onChange={(e) => setToken1Symbol(e.target.value)}
                    className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-md text-white"
                    placeholder="USDC"
                  />
                </div>
              </div>

              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label className="block text-sm font-medium text-gray-400 mb-2">
                    Initial {token0Symbol} Price
                  </label>
                  <input
                    type="number"
                    value={initialPrice0}
                    onChange={(e) => setInitialPrice0(e.target.value)}
                    className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-md text-white"
                    placeholder="2000"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-gray-400 mb-2">
                    Current {token0Symbol} Price
                  </label>
                  <input
                    type="number"
                    value={currentPrice0}
                    onChange={(e) => setCurrentPrice0(e.target.value)}
                    className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-md text-white"
                    placeholder="2400"
                  />
                </div>
              </div>

              <div>
                <label className="block text-sm font-medium text-gray-400 mb-2">
                  Liquidity Amount (USD)
                </label>
                <input
                  type="number"
                  value={liquidityAmount}
                  onChange={(e) => setLiquidityAmount(e.target.value)}
                  className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-md text-white"
                  placeholder="10000"
                />
              </div>

              <Button onClick={calculateIL} disabled={loading} className="w-full">
                {loading ? 'Calculating...' : 'Calculate Impermanent Loss'}
              </Button>
            </div>

            {/* Results */}
            <div className="space-y-4">
              {ilData ? (
                <>
                  <div className="bg-gray-700 p-4 rounded-lg">
                    <div className="flex items-center justify-between mb-2">
                      <span className="text-gray-400">Current IL</span>
                      <span className={`font-bold ${ilData.current_il < 0 ? 'text-red-500' : 'text-green-500'}`}>
                        {analyticsUtils.formatCurrency(ilData.current_il)}
                      </span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-gray-400">IL Percentage</span>
                      <span className={`font-bold ${ilData.current_il_percentage < 0 ? 'text-red-500' : 'text-green-500'}`}>
                        {analyticsUtils.formatPercentage(ilData.current_il_percentage)}
                      </span>
                    </div>
                  </div>

                  <div className="bg-gray-700 p-4 rounded-lg">
                    <div className="flex items-center justify-between mb-2">
                      <span className="text-gray-400">Max IL</span>
                      <span className="font-bold text-red-500">
                        {analyticsUtils.formatCurrency(ilData.max_il)}
                      </span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-gray-400">Max IL Percentage</span>
                      <span className="font-bold text-red-500">
                        {analyticsUtils.formatPercentage(ilData.max_il_percentage)}
                      </span>
                    </div>
                  </div>

                  <div className="bg-gray-700 p-4 rounded-lg">
                    <div className="flex items-center justify-between mb-2">
                      <span className="text-gray-400">Breakeven {token0Symbol}</span>
                      <span className="font-bold text-white">
                        ${ilData.breakeven_price_token0.toFixed(2)}
                      </span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-gray-400">Breakeven {token1Symbol}</span>
                      <span className="font-bold text-white">
                        ${ilData.breakeven_price_token1.toFixed(2)}
                      </span>
                    </div>
                  </div>
                </>
              ) : (
                <div className="bg-gray-700 p-8 rounded-lg text-center">
                  <Info className="h-12 w-12 text-gray-500 mx-auto mb-4" />
                  <p className="text-gray-400">Enter values and click calculate to see IL analysis</p>
                </div>
              )}
            </div>
          </div>
        </CardContent>
      </Card>

      {/* IL Explanation */}
      <Card className="bg-gray-800 border-gray-700">
        <CardHeader>
          <CardTitle className="text-white">What is Impermanent Loss?</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="prose prose-gray max-w-none">
            <p className="text-gray-300 mb-4">
              Impermanent loss occurs when providing liquidity to an automated market maker (AMM) 
              and the price ratio of your deposited tokens changes compared to when you deposited them.
            </p>
            <p className="text-gray-300">
              The loss is "impermanent" because it can be recovered if the price ratio returns to the 
              original state. However, if you withdraw your liquidity when the ratio has changed, 
              the loss becomes permanent.
            </p>
          </div>
        </CardContent>
      </Card>
    </div>
  );
};

export default ImpermanentLossCalculator;