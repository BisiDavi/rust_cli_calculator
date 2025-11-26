use std::io;

//Goal - Create a CLI Calculator that support the following operations
// Addition, Subtraction, Multiplication and Division

fn main() {
    let mut input = String::new();

    struct MathOperations;

    impl MathOperations {
        pub const ADDITION: u8 = 1;
        pub const SUBTRACTION: u8 = 2;
        pub const MULTIPLICATION: u8 = 3;
        pub const DIVISION: u8 = 4;
    }

    println!("Welcome to the CLI Calculator \nHere is how it works: \n1. Enter a number \n2. Select an operation \n3. Enter the second number \n4.Result is displayed");

    io::stdin()
        .read_line(&mut input)
        .expect("User is expected to enter a number");

    let operation_first_number: f64 = input.trim().parse().expect("Please enter a number");

    println!("Select an operation \n 1. Addition enter 1\n 2. Subtraction enter 2\n 3. Multiplication enter 3\n 4. Division enter 4");

    let mut calculator_operation = String::new();

    io::stdin().read_line(&mut calculator_operation).expect("Please enter a number");

    let selected_calculator_operation:u8 = calculator_operation.trim().parse().expect("Please enter a number");

    match selected_calculator_operation {
        MathOperations::ADDITION => println!("Addition selected, please enter the next number"),
        MathOperations::SUBTRACTION => println!("Subtraction selected, please enter the next number"),
        MathOperations::MULTIPLICATION => println!("Multiplication selected, please enter the next number"),
        MathOperations::DIVISION => println!("Division selected, please enter the next number"),
        _ => println!("No operation for this entry, {}", selected_calculator_operation)
    }

    let mut input_2 = String::new();

    io::stdin()
        .read_line(&mut input_2)
        .expect("Please enter a number");

    let operation_second_number:f64 = input_2.trim().parse().expect("Input must be a number");

    match selected_calculator_operation {
        MathOperations::ADDITION => {
            let result = operation_first_number + operation_second_number;
            println!("\n{} + {} = {}", operation_first_number, operation_second_number, result );
        },
        MathOperations::SUBTRACTION => {
        let result = operation_first_number - operation_second_number;
        println!("\n{} - {} = {}", operation_first_number, operation_second_number, result );
        },
        MathOperations::MULTIPLICATION  => {
        let result = operation_first_number * operation_second_number;
        println!("\n{} * {} = {}", operation_first_number, operation_second_number, result );
        } ,
        MathOperations::DIVISION => {
        let result = operation_first_number / operation_second_number;
        println!("\n{} / {} = {}", operation_first_number, operation_second_number, result );
        },
        _ => {
            println!("No operation for this entry, {}", selected_calculator_operation)
        }
    }
}
