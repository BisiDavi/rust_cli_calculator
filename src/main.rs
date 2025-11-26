use std::io;

//Goal - Create a CLI Calculator

fn main() {
    let mut input = String::new();

    println!("Welcome to the CLI Calculator \nHere is how it works: \n1. Enter a number \n2. Select an operation \n3. Enter the second number \n4.Result is displayed");

    io::stdin()
        .read_line(&mut input)
        .expect("User is expected to enter a number");

    let operation_first_number: f64 = input.trim().parse().expect("Please enter a number");

    println!("Select an operation \n 1. Addition enter 1\n 2. Subtraction enter 2\n 3. Multiplication enter 3\n 4. Division enter 4");

    let mut calculator_operation = String::new();

    io::stdin().read_line(&mut calculator_operation).expect("Please enter a number");

    let selected_calculator_operation:u32 = calculator_operation.trim().parse().expect("Please enter a number");

    match selected_calculator_operation {
        1 => println!("Addition selected, please enter the next number"),
        2 => println!("Subtraction selected, please enter the next number"),
        3 => println!("Multiplication selected, please enter the next number"),
        4 => println!("Division selected, please enter the next number"),
        _ => println!("No operation for this entry, {}", selected_calculator_operation)
    }

    let mut input_2 = String::new();

    io::stdin()
        .read_line(&mut input_2)
        .expect("Please enter a number");

    let operation_second_number:f64 = input_2.trim().parse().expect("Input must be a number");

    match selected_calculator_operation {
        1 => {
            let result = operation_first_number + operation_second_number;
            println!("\n{} + {} = {}", operation_first_number, operation_second_number, result );
        },
        2 => {
        let result = operation_first_number - operation_second_number;
        println!("\n{} - {} = {}", operation_first_number, operation_second_number, result );
        },
        3  => {
        let result = operation_first_number * operation_second_number;
        println!("\n{} * {} = {}", operation_first_number, operation_second_number, result );
        } ,
        4 => {
        let result = operation_first_number / operation_second_number;
        println!("\n{} / {} = {}", operation_first_number, operation_second_number, result );
        },
        _ => {
            println!("No operation for this entry, {}", selected_calculator_operation)
        }
    }
}
