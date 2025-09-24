import axios from "axios";
import { appConfig } from "../../config";
import {
  PortfolioAnalytics,
  PortfolioSummary,
  PerformanceChart,
  ImpermanentLoss,
  CorrelationAnalysis,
  RiskManagementConfig,
  GetAnalyticsRequest,
  UpdateRiskConfigRequest,
  ImpermanentLossRequest,
  StopLossConfig,
  TakeProfitConfig,
  AlertSubscription,
} from "../../types/analytics";

// Create axios instance with base configuration
const api = axios.create({
  baseURL: appConfig.env.API_BASE_URL,
  timeout: appConfig.env.API_TIMEOUT,
  headers: {
    "Content-Type": "application/json",
  },
});

// Request interceptor for logging
api.interceptors.request.use(
  (config) => {
    if (appConfig.env.ENABLE_API_LOGGING) {
      console.log(
        `[Analytics API] Making ${config.method?.toUpperCase()} request to ${config.url}`
      );
    }
    return config;
  },
  (error) => {
    if (appConfig.env.ENABLE_API_LOGGING) {
      console.error("[Analytics API] Request error:", error);
    }
    return Promise.reject(error);
  }
);

// Response interceptor for error handling
api.interceptors.response.use(
  (response) => {
    if (appConfig.env.ENABLE_API_LOGGING) {
      console.log(`[Analytics API] Response from ${response.config.url}:`, response.status);
    }
    return response;
  },
  (error) => {
    if (appConfig.env.ENABLE_API_LOGGING) {
      console.error("[Analytics API] Error:", error);
      if (error.response) {
        console.error("Error data:", error.response.data);
        console.error("Error status:", error.response.status);
      } else if (error.request) {
        console.error("No response received:", error.request);
      } else {
        console.error("Error setting up request:", error.message);
      }
    }
    return Promise.reject(error);
  }
);

// Portfolio Analytics API
export const analyticsApi = {
  // Get comprehensive portfolio analytics
  getPortfolioAnalytics: async (request: GetAnalyticsRequest): Promise<PortfolioAnalytics> => {
    const response = await api.post<PortfolioAnalytics>("/api/v1/analytics/portfolio", request);
    return response.data;
  },

  // Get portfolio summary
  getPortfolioSummary: async (accountAddress: string): Promise<PortfolioSummary> => {
    const response = await api.get<PortfolioSummary>(`/api/v1/analytics/summary/${accountAddress}`);
    return response.data;
  },

  // Get performance chart data
  getPerformanceChart: async (accountAddress: string, timeframe: string): Promise<PerformanceChart> => {
    const response = await api.get<PerformanceChart>(
      `/api/v1/analytics/performance/${accountAddress}/${timeframe}`
    );
    return response.data;
  },

  // Calculate impermanent loss
  calculateImpermanentLoss: async (request: ImpermanentLossRequest): Promise<ImpermanentLoss> => {
    const response = await api.post<ImpermanentLoss>("/api/v1/analytics/impermanent-loss", request);
    return response.data;
  },

  // Get correlation analysis
  getCorrelationAnalysis: async (accountAddress: string): Promise<CorrelationAnalysis> => {
    const response = await api.get<CorrelationAnalysis>(`/api/v1/analytics/correlation/${accountAddress}`);
    return response.data;
  },
};

// Risk Management API
export const riskApi = {
  // Get risk management configuration
  getRiskConfig: async (accountAddress: string): Promise<RiskManagementConfig> => {
    const response = await api.get<RiskManagementConfig>(`/api/v1/risk/config/${accountAddress}`);
    return response.data;
  },

  // Update risk management configuration
  updateRiskConfig: async (request: UpdateRiskConfigRequest): Promise<RiskManagementConfig> => {
    const response = await api.post<RiskManagementConfig>("/api/v1/risk/config", request);
    return response.data;
  },

  // Set stop-loss configuration
  setStopLoss: async (config: StopLossConfig): Promise<string> => {
    const response = await api.post<string>("/api/v1/risk/stop-loss", config);
    return response.data;
  },

  // Set take-profit configuration
  setTakeProfit: async (config: TakeProfitConfig): Promise<string> => {
    const response = await api.post<string>("/api/v1/risk/take-profit", config);
    return response.data;
  },

  // Subscribe to alerts
  subscribeToAlerts: async (subscription: AlertSubscription): Promise<string> => {
    const response = await api.post<string>("/api/v1/risk/alerts/subscribe", subscription);
    return response.data;
  },
};

// Utility functions
export const analyticsUtils = {
  // Format currency values
  formatCurrency: (value: number, currency = "USD"): string => {
    return new Intl.NumberFormat("en-US", {
      style: "currency",
      currency,
      minimumFractionDigits: 2,
      maximumFractionDigits: 2,
    }).format(value);
  },

  // Format percentage values
  formatPercentage: (value: number, decimals = 2): string => {
    return `${value.toFixed(decimals)}%`;
  },

  // Format APY values
  formatAPY: (value: number): string => {
    return `${value.toFixed(1)}% APY`;
  },

  // Get risk level color and description
  getRiskLevel: (score: number): { level: string; color: string; description: string } => {
    if (score <= 25) {
      return { level: "Low", color: "text-green-500", description: "Conservative risk profile" };
    } else if (score <= 50) {
      return { level: "Medium", color: "text-yellow-500", description: "Moderate risk profile" };
    } else if (score <= 75) {
      return { level: "High", color: "text-orange-500", description: "Aggressive risk profile" };
    } else {
      return { level: "Critical", color: "text-red-500", description: "High risk - immediate attention needed" };
    }
  },

  // Get PnL color based on value
  getPnLColor: (value: number): string => {
    return value >= 0 ? "text-green-500" : "text-red-500";
  },

  // Calculate time ago from timestamp
  getTimeAgo: (timestamp: number): string => {
    const now = Date.now() / 1000;
    const diff = now - timestamp;
    
    if (diff < 60) return "Just now";
    if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
    return `${Math.floor(diff / 86400)}d ago`;
  },

  // Generate chart colors
  getChartColors: () => ({
    primary: "#00ff88",
    secondary: "#ff0066",
    success: "#10b981",
    warning: "#f59e0b",
    danger: "#ef4444",
    info: "#06b6d4",
    gradient: "linear-gradient(45deg, #00ff88, #0099ff)",
  }),

  // Validate account address
  isValidAccountAddress: (address: string): boolean => {
    // Basic validation for Hedera account ID format
    return /^0\.0\.\d+$/.test(address) || /^0x[a-fA-F0-9]{40}$/.test(address);
  },
};

export default api;