import React from 'react';
import { useWalletInterface } from '../services/wallets/useWalletInterface';
import AnalyticsDashboard from '../components/analytics/AnalyticsDashboard';

const AnalyticsPage: React.FC = () => {
  const { accountId } = useWalletInterface();

  if (!accountId) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="text-center">
          <h2 className="text-2xl font-bold text-white mb-4">Connect Your Wallet</h2>
          <p className="text-gray-400">Please connect your wallet to view portfolio analytics</p>
        </div>
      </div>
    );
  }

  return <AnalyticsDashboard accountAddress={accountId} />;
};

export default AnalyticsPage;