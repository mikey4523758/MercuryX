import { OrderRequest, MarketData } from '../types';

const BASE_URL = 'http://localhost:3000';

export const placeOrder = async (order: OrderRequest): Promise<any> => {
  try {
    const response = await fetch(`${BASE_URL}/order`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(order),
    });
    if (!response.ok) {
      const errorData = await response.json().catch(() => ({}));
      throw new Error(errorData.message || `Failed to place order: ${response.statusText}`);
    }
    return response.json();
  } catch (error) {
    console.error("API Error (placeOrder):", error);
    throw error;
  }
};

export const fetchOrderBook = async (): Promise<MarketData> => {
  try {
    const response = await fetch(`${BASE_URL}/orderbook`);
    if (!response.ok) {
      throw new Error(`Failed to fetch order book: ${response.statusText}`);
    }
    return response.json();
  } catch (error) {
    console.error("API Error (fetchOrderBook):", error);
    throw error;
  }
};