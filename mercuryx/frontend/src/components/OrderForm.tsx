import React, { useState } from 'react';
import { placeOrder } from '../services/api';
import { OrderRequest, OrderSide } from '../types';

export const OrderForm = () => {
  const [price, setPrice] = useState<number>(50000); // Default $500
  const [qty, setQty] = useState<number>(1);
  const [symbol, setSymbol] = useState<string>("BTC");

  const handleSubmit = async (side: OrderSide) => {
    if (price <= 0 || qty <= 0) {
      alert('Price and Quantity must be greater than zero.');
      return;
    }

    const order: OrderRequest = {
      trader_id: "12345678-1234-1234-1234-1234567890ab", // Matches your successful curl
      symbol: symbol,
      price: Math.round(price * 100), // Ensure it's an integer for Rust
      quantity: qty,
      side: side,
      order_type: 'Limit'
    };

    try {
      await placeOrder(order);
      console.log(`${side} order placed successfully`);
    } catch (err) {
      console.error("Failed to place order:", err);
    }
  };

  return (
    <div className="bg-gray-900 border border-gray-700 p-4 rounded-lg shadow-xl">
      <h3 className="text-gray-400 text-xs font-bold uppercase mb-4 tracking-widest">Trade Terminal</h3>
      <div className="space-y-4">
        <div>
          <label className="text-[10px] text-gray-500 uppercase mb-1 block">Asset Symbol</label>
          <input 
            type="text" 
            className="w-full bg-gray-800 border border-gray-700 p-2 rounded text-white font-mono focus:border-emerald-500 outline-none transition-colors" 
            value={symbol}
            onChange={(e) => setSymbol(e.target.value.toUpperCase())}
          />
        </div>
        <div>
          <label className="text-[10px] text-gray-500 uppercase mb-1 block">Price ($)</label>
          <input 
            type="number" 
            className="w-full bg-gray-800 border border-gray-700 p-2 rounded text-white font-mono" 
            value={price}
            onChange={(e) => setPrice(Number(e.target.value))}
          />
        </div>
        <div>
          <label className="text-[10px] text-gray-500 uppercase mb-1 block">Quantity</label>
          <input 
            type="number" 
            className="w-full bg-gray-800 border border-gray-700 p-2 rounded text-white font-mono" 
            value={qty}
            onChange={(e) => setQty(Number(e.target.value))}
          />
        </div>
        <div className="flex gap-2 pt-2">
          <button 
            onClick={() => handleSubmit('Buy')} 
            className="flex-1 bg-emerald-600 hover:bg-emerald-500 text-white font-bold py-3 rounded transition-all active:scale-95"
          >
            BUY
          </button>
          <button 
            onClick={() => handleSubmit('Sell')} 
            className="flex-1 bg-rose-600 hover:bg-rose-500 text-white font-bold py-3 rounded transition-all active:scale-95"
          >
            SELL
          </button>
        </div>
      </div>
    </div>
  );
};