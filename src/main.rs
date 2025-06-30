use std::f32::NAN;
use std::rc::Rc;
use std::cell::RefCell;
use orderbook_rs::*;

fn main() {
    let mut orderbook = OrderBook::new();
    let order_id_0 = 0;
    let o0:Order = Order::new(order_id_0, OrderType::GoodTillCancel, Side::Buy, OrderedFloat(93.02), 5);
    let order_id_1 = 1;
    let o1:Order = Order::new(order_id_1, OrderType::GoodTillCancel, Side::Buy, OrderedFloat(100.02), 5);
    let order_id_2 = 2;
    let o2:Order = Order::new(order_id_2, OrderType::Market, Side::Sell, OrderedFloat(NAN), 12);
    let order_id_3 = 3;
    let o3:Order = Order::new(order_id_3, OrderType::GoodTillCancel, Side::Sell, OrderedFloat(100.02), 10);
    let order_id_4 = 4;
    let o4:Order = Order::new(order_id_4, OrderType::FillAndKill, Side::Buy, OrderedFloat(100.4), 27);
    let order_id_5 = 5;
    let o5:Order = Order::new(order_id_5, OrderType::GoodTillCancel, Side::Sell, OrderedFloat(90.0), 30);

    let order_id_6 = 6;
    let o6:Order = Order::new(order_id_6, OrderType::FillOrKill, Side::Buy, OrderedFloat(100.02), 20);
    let order_id_7 = 7;
    let o7:Order = Order::new(order_id_7, OrderType::GoodTillCancel, Side::Sell, OrderedFloat(99.1), 10);
    if let Some(trades) = orderbook.add_order(Rc::new(RefCell::new(o0))){
        print_trades(&trades);
    };
    if let Some(trades) = orderbook.add_order(Rc::new(RefCell::new(o1))){
        print_trades(&trades);
    };
    if let Some(trades) = orderbook.add_order(Rc::new(RefCell::new(o2))){
        print_trades(&trades);
    };
    if let Some(trades) = orderbook.add_order(Rc::new(RefCell::new(o3))){
        print_trades(&trades);
    };
    if let Some(trades) = orderbook.add_order(Rc::new(RefCell::new(o4))){
        print_trades(&trades);
    };
    if let Some(trades) = orderbook.add_order(Rc::new(RefCell::new(o5))){
        print_trades(&trades);
    };
    if let Some(trades) = orderbook.add_order(Rc::new(RefCell::new(o6))){
        print_trades(&trades);
    };
    if let Some(trades) = orderbook.add_order(Rc::new(RefCell::new(o7))){
        print_trades(&trades);
    };

    println!("OrderBook size: {}", orderbook.size());
    // orderbook.cancel_order(order_id);
    orderbook.print_orderbook();
}
