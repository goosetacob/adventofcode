use anyhow::Result;

pub fn solve(input: &str) -> Result<String> {
    let max_bank_voltages: Vec<u32> = input
        .trim()
        .split_whitespace()
        .into_iter()
        .map(|bank| {
            // find largest 2 digit to turn 'on'
            let mut possible_voltages = vec![];
            println!("{}", bank);
            for (index, curr_battery_str) in bank.char_indices() {
                println!("first loop: {} {}", index, curr_battery_str);
                for next_batter_str in bank[index + 1..].chars() {
                    println!("second loop: {} {}", curr_battery_str, next_batter_str);
                    possible_voltages.push(
                        format!("{}{}", curr_battery_str, next_batter_str)
                            .parse::<u32>()
                            .expect("invalid number"),
                    );
                }
            }

            possible_voltages.iter().max().copied().unwrap_or(0)
        })
        .collect();

    let sum_bank_voltages: u32 = max_bank_voltages.iter().sum();
    println!("{:?}", max_bank_voltages);
    Ok(sum_bank_voltages.to_string())
}
