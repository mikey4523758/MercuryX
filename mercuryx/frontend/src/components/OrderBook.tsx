import React from 'react';

interface Order {
  remaining_quantity: number;
}

interface OrderBookProps {
  bids?: Record<string, Order[]>; // Made optional with ?
  asks?: Record<string, Order[]>; // Made optional with ?
}

export const OrderBook = ({ bids = {}, asks = {} }: OrderBookProps) => {
  const renderRows = (data: Record<string, Order[]>, colorClass: string) => {
    // Guard: If data is null/undefined or empty, show a placeholder
    if (!data || Object.keys(data).length === 0) {
      return <div className="p-4 text-gray-600 text-center italic text-xs">No active orders</div>;
    }

    return Object.entries(data)
      .sort(([a], [b]) => parseFloat(b) - parseFloat(a))
      .map(([price, orders]) => {
        const totalQty = orders.reduce((acc, o) => acc + o.remaining_quantity, 0);
        return (
          <div key={price} className="flex justify-between px-4 py-1 text-sm font-mono border-b border-gray-800">
            <span className={colorClass}>${(parseInt(price) / 100).toFixed(2)}</span>
            <span className="text-gray-300">{totalQty}</span>
          </div>
        );
      });
  };

  return (
    <div className="bg-gray-900 border border-gray-700 rounded-lg overflow-hidden h-full">
      <div className="bg-gray-800 p-2 text-xs font-bold uppercase text-gray-400">Order Book</div>
      <div className="grid grid-cols-2 gap-0">
        <div className="border-r border-gray-800">
          <div className="p-2 text-center text-red-400 text-xs border-b border-gray-800">ASKS</div>
          {renderRows(asks, 'text-red-500')}
        </div>
        <div>
          <div className="p-2 text-center text-green-400 text-xs border-b border-gray-800">BIDS</div>
          {renderRows(bids, 'text-green-500')}
        </div>
      </div>
    </div>
  );
};