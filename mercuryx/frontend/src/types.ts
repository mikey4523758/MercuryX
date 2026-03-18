export type OrderSide = 'Buy' | 'Sell';
export type OrderType = 'Limit' | 'Market';

export interface OrderRequest {
  trader_id: string;   // UUID string
  symbol: string;      // e.g., "BTC"
  price: number;       // Integer (cents/ticks)
  quantity: number;    // Integer
  side: OrderSide;
  order_type: OrderType;
}

export interface Order {
  remaining_quantity: number;
}

export interface MarketData {
  bids: Record<string, Order[]>;
  asks: Record<string, Order[]>;
  trades: Trade[];
}

export interface Trade {
  trade_id: string;
  timestamp: string;
  price: number;
  quantity: number;
}