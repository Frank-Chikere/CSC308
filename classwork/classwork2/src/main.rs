fn main() {
    let bill = 12000.0; 

    let (discount_percent, final_bill) = if bill > 10000.0 {
        (15.0, bill - (bill * 0.15))
    } else if bill > 5000.0 {
        (10.0, bill - (bill * 0.10))
    } else {
        (0.0, bill)
    };

    println!("original bill: {}", bill);
    println!("discount applied: {}%", discount_percent);
    println!("final bill: {}", final_bill);
}
