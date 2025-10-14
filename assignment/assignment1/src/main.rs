use std::io;

fn main() {
    println!("Enter energy consumption in kWh: ");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let units: f64 = input.trim().parse().expect("Please enter a valid number");

    let rate = if units > 200.0 {
        30.0
    } else if units > 100.0 {
        25.0
    } else {
        20.0
    };

    let total_bill = units * rate;

    println!("Energy used: {} kWh", units);
    println!("Rate per unit: ₦{}", rate);
    println!("Total bill: ₦{}", total_bill);
}
