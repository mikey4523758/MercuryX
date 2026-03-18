import { useEffect, useRef, useState } from 'react';

export const useMarketSocket = () => {
  const [trades, setTrades] = useState<any[]>([]);
  const [orderBook, setOrderBook] = useState({ bids: {}, asks: {} });
  const socketRef = useRef<WebSocket | null>(null);
  const WS_URL = process.env.REACT_APP_WS_URL || 'ws://localhost:3000/ws/market';

  useEffect(() => {
    const socket = new WebSocket(WS_URL);
    socketRef.current = socket;

    socket.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        if (data.TradeOccurred) {
          setTrades((prev) => [data.TradeOccurred, ...prev].slice(0, 50));
        } else if (data.OrderBookUpdate) {
          setOrderBook(data.OrderBookUpdate);
        }
      } catch (error) {
        console.error('Error parsing WebSocket message:', error);
      }
    };

    socket.onerror = (error) => {
      console.error('WebSocket error:', error);
    };

    return () => {
      socket.close();
      socketRef.current = null;
    };
  }, [WS_URL]);

  return { trades, orderBook };
};