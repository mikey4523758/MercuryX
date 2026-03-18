import React from 'react';

interface Trade {
  trade_id: string;
  timestamp: string;
  price: number;
  quantity: number;
}

// We add a default empty object {} in the arguments to prevent destructuring errors
export const TradeFeed = ({ trades }: { trades?: Trade[] }) => {
  
  // 1. HARD GUARD: If trades is null, undefined, or not an array, show empty state
  if (!trades || !Array.isArray(trades)) {
    return (
      <div className="bg-gray-900 border border-gray-700 rounded-lg h-64 overflow-y-auto">
        <div className="bg-gray-800 p-2 text-xs font-bold uppercase text-gray-400 sticky top-0">Recent Trades</div>
        <div className="p-8 text-gray-600 text-center italic text-xs">
          Connecting to market feed...
        </div>
      </div>
    );
  }

  // 2. SUCCESS STATE: Only runs if trades is a valid array
  return (
    <div className="bg-gray-900 border border-gray-700 rounded-lg h-64 overflow-y-auto">
      <div className="bg-gray-800 p-2 text-xs font-bold uppercase text-gray-400 sticky top-0">Recent Trades</div>
      
      {trades.length === 0 ? (
        <div className="p-8 text-gray-600 text-center italic text-xs">
          No trades yet.
        </div>
      ) : (
        trades.map((trade) => (
          <div key={trade.trade_id} className="flex justify-between p-2 text-xs border-b border-gray-800 font-mono">
            <span className="text-gray-500">
              {new Date(trade.timestamp).toLocaleTimeString()}
            </span>
            <span className="text-white font-bold">
              ${(trade.price / 100).toFixed(2)}
            </span>
            <span className="text-blue-400">{trade.quantity} qty</span>
          </div>
        ))
      )}
    </div>
  );
};