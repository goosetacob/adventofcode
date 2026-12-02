use anyhow::Result;

pub fn solve(input: &str) -> Result<String> {
    let target = 12;
    let max_bank_voltages: Vec<u32> = input
        .trim()
        .split_whitespace()
        .into_iter()
        .map(|bank| {
            println!("\n\n");
            let batteries: Vec<u32> = bank.chars().map(|c| c.to_digit(10).unwrap()).collect();
            let num_batteries = batteries.len();
            let mut possible_voltage: Vec<u32> = vec![];
            println!("batteries: {:?}", batteries);

            let mut battery_idx = 0;
            while battery_idx < num_batteries {
                println!("battery_idx: {}", battery_idx);
                println!("battery: {}", batteries[battery_idx]);

                println!("target: {:?}", target);
                println!("possible_voltage: {:?}", possible_voltage);
                let window_size = (num_batteries - battery_idx) - (target - possible_voltage.len());
                println!("window_size: {}", window_size);
                if window_size <= 0 {
                    // done - take what's left
                    println!("window: {:?}", &batteries[battery_idx..]);
                    possible_voltage.extend(&batteries[battery_idx..]);
                    break;
                } else {
                    // look for the largest digit in the window
                    let window = &batteries[battery_idx..battery_idx + window_size];
                    println!("window: {:?}", window);

                    if let Some((max_index, max_value)) =
                        window.iter().enumerate().min_by_key(|(_, &value)| value)
                    {
                        println!("max_index: {}", max_index);
                        println!("max_value: {}", max_value);
                        possible_voltage.push(*max_value);
                        battery_idx += max_index;
                    }
                }
                println!("--");
            }

            // for (index, battery) in batteries.iter().enumerate() {
            //     // 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14
            //     // 9 8 7 6 5 4 3 2 1 1 1  1  1  1  1
            //
            //     println!("num_batteries: {}", num_batteries);
            //     println!("index: {}", index);
            //     println!("possible_voltage: {:?}", possible_voltage);
            //     let window_size = (num_batteries - index) - target;
            //     if window_size <= 0 {
            //         // take the rest
            //         break;
            //     } else {
            //         // look in the window and take the largest digit
            //         let window = &batteries[index..window_size];
            //         println!("window: {:?}", window);
            //     }
            //     // let _window = &bank[index..window_size];
            //     println!("window_size: {}", window_size);
            //     println!("-");
            //
            //     // println!("first loop: {} {}", index, curr_battery_str);
            //     // for next_batter_str in bank[index + 1..].chars() {
            //     //     println!("second loop: {} {}", curr_battery_str, next_batter_str);
            //     //     possible_voltage.push(
            //     //         format!("{}{}", curr_battery_str, next_batter_str)
            //     //             .parse::<u32>()
            //     //             .expect("invalid number"),
            //     //     );
            //     // }
            // }

            possible_voltage.iter().max().copied().unwrap_or(0)
        })
        .collect();

    for number in 1..6 {
        println!("Number is: {}", number);
    }

    let sum_bank_voltages: u32 = max_bank_voltages.iter().sum();
    println!("{:?}", max_bank_voltages);
    Ok(sum_bank_voltages.to_string())
}
