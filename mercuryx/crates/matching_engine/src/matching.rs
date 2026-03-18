use crate::order::{Order, OrderSide, OrderType, OrderStatus};
use crate::order_book::OrderBook;
use crate::trade::Trade;
use std::collections::VecDeque;
use log::info;

pub struct MatchResult {
    pub trades: Vec<Trade>,
    pub remaining_order: Option<Order>,
}

pub fn match_order(mut incoming_order: Order, book: &mut OrderBook) -> MatchResult {
    info!("Matching incoming order: {:?}", incoming_order);
    let mut trades = Vec::new();

    match incoming_order.side {
        OrderSide::Buy => {
            // Match against Asks (lowest price first)
            while incoming_order.remaining_quantity > 0 {
                let best_ask_price = match book.best_ask() {
                    Some(price) if incoming_order.order_type == OrderType::Market || price <= incoming_order.price => price,
                    _ => break,
                };

                if let Some(orders_at_level) = book.asks.get_mut(&best_ask_price) {
                    process_level(&mut incoming_order, orders_at_level, &mut trades);
                    if orders_at_level.is_empty() {
                        book.asks.remove(&best_ask_price);
                    }
                }
            }
        }
        OrderSide::Sell => {
            // Match against Bids (highest price first)
            while incoming_order.remaining_quantity > 0 {
                let best_bid_price = match book.best_bid() {
                    Some(price) if incoming_order.order_type == OrderType::Market || price >= incoming_order.price => price,
                    _ => break,
                };

                if let Some(orders_at_level) = book.bids.get_mut(&best_bid_price) {
                    process_level(&mut incoming_order, orders_at_level, &mut trades);
                    if orders_at_level.is_empty() {
                        book.bids.remove(&best_bid_price);
                    }
                }
            }
        }
    }

    let remaining_order = if incoming_order.remaining_quantity > 0 && incoming_order.order_type == OrderType::Limit {
        Some(incoming_order)
    } else {
        None
    };

    MatchResult { trades, remaining_order }
}

fn process_level(incoming: &mut Order, resting_orders: &mut VecDeque<Order>, trades: &mut Vec<Trade>) {
    info!("Processing level for incoming order: {:?}", incoming);
    while incoming.remaining_quantity > 0 {
        if let Some(mut resting) = resting_orders.pop_front() {
            let match_qty = std::cmp::min(incoming.remaining_quantity, resting.remaining_quantity);
            
            // Create trade at resting order's price (Price Improvement for taker)
            trades.push(Trade::new(
                if incoming.side == OrderSide::Buy { incoming.id } else { resting.id },
                if incoming.side == OrderSide::Sell { incoming.id } else { resting.id },
                resting.price,
                match_qty,
            ));

            incoming.remaining_quantity -= match_qty;
            resting.remaining_quantity -= match_qty;

            incoming.status = if incoming.remaining_quantity == 0 { OrderStatus::Filled } else { OrderStatus::PartiallyFilled };
            
            if resting.remaining_quantity > 0 {
                resting.status = OrderStatus::PartiallyFilled;
                resting_orders.push_front(resting);
                break; 
            }
        } else {
            break;
        }
    }
}