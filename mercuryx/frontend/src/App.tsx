import React, { useState, useEffect } from 'react';
import { OrderBook } from './components/OrderBook';
import { OrderForm } from './components/OrderForm';
import { TradeFeed } from './components/TradeFeed';

// This matches the JSON your Rust backend sends
interface MarketData {
  bids: Record<string, any>;
  asks: Record<string, any>;
  trades: any[];
}

function App() {
  // 1. Setup the state with empty defaults so it never crashes
  const [marketData, setMarketData] = useState<MarketData>({
    bids: {},
    asks: {},
    trades: []
  });

  // 2. Fetch data from your Rust backend (Port 3000)
  useEffect(() => {
    const fetchData = async () => {
      try {
        const response = await fetch('http://localhost:3000/orderbook');
        if (response.ok) {
          const data = await response.json();
          // Assuming your Rust API returns { bids: {...}, asks: {...} }
          setMarketData({
            bids: data.bids || {},
            asks: data.asks || {},
            trades: data.trades || []
          });
        }
      } catch (error) {
        console.error("Backend unreachable. Is the Rust server running on port 3000?");
      }
    };

    // Initial fetch + poll every 1 second
    fetchData();
    const interval = setInterval(fetchData, 1000);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="min-h-screen bg-slate-950 p-4 font-mono text-slate-100">
      <header className="border-b border-slate-800 pb-4 mb-6">
        <h1 className="text-2xl font-bold text-emerald-500 tracking-tighter">
          MERCURY_X <span className="text-slate-500">//</span> TERMINAL
        </h1>
      </header>
      
      <div className="grid grid-cols-1 md:grid-cols-12 gap-6">
        <div className="md:col-span-3">
          <OrderForm />
        </div>
        <div className="md:col-span-6">
          {/* 3. Pass the live data into the components */}
          <OrderBook bids={marketData.bids} asks={marketData.asks} />
        </div>
        <div className="md:col-span-3">
          <TradeFeed trades={marketData.trades} />
        </div>
      </div>
    </div>
  );
}

export default App;