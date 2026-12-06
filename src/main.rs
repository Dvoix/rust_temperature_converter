use std::io::{self, Write};

fn main() {
    println!("1. Celsius to Fahrenheit");

    println!("2. Fahrenheit to Celsius");

    print!("Enter your choice: ");
    io::stdout().flush().unwrap();

    let mut user_choice: String = String::new();

    io::stdin().read_line(&mut user_choice).unwrap();

    let n_user_choice: u8 = user_choice.trim().parse::<u8>().expect("PLS enter a num");

    match n_user_choice {
        1 => {
            print!("Enter Temperature in celsius: ");
            io::stdout().flush().unwrap();

            let mut input: String = String::new();

            read_from_terminal(&mut input);

            let parsed_input: f64 = input.trim().parse::<f64>().expect("Fail");

            println!(
                "Temperature in Fahrenheit scale {}",
                celsius_to_fahrenheit(parsed_input)
            );
        }

        2 => {
            print!("Enter Temperature in fahrenheit: ");
            io::stdout().flush().unwrap();

            let mut input: String = String::new();

            read_from_terminal(&mut input);

            let parsed_input: f64 = input.trim().parse::<f64>().expect("Fail");

            println!(
                "Temperature in celsius scale {}",
                fahrenheit_to_celsius(parsed_input)
            )
        }

        _ => {
            println!("Invalid input")
        }
    }
}

fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    let value: f64 = celsius * 9.0 / 5.0 + 32.0;

    value
}

fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    let value: f64 = (fahrenheit - 32.0) * 5.0 / 9.0;

    value
}

fn read_from_terminal(input: &mut String) {
    io::stdin().read_line(input).expect("Fail to handel input");
}
