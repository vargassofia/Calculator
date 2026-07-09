use std::io; // Standars input/output library into scope, to read user's input

fn main() {
   println!("Calculator");
   println!("Available operations: +, -, *, /, %");
   println!("Please enter an expression (e.g., 2 + 2 or 3 * 4 * 5):");
   // Here begins the user input
   let mut input = String::new(); // Creates an empty string to store the user's input
   io::stdin().read_line(&mut input).expect("Failed to read line"); /* This will read a text line, stores it in the input variable
    and crashes the program if reading fails*/ 
   // Parsing the input into tokens 
   let tokens: Vec<&str> = input.trim() // Removes whitespace from the beginning and end of the input string
   .split_whitespace()// Splits the input into tokens
   .collect(); // Gathers the tokens into a vector of string slices

   if tokens.len() !=3 && tokens.len() !=5 { // Len function will check that the input contains exactly three parts 
    // Number, Operator, Number
      println!("Invalid input. Please enter an expression in the format: number operator number");
      return;
   }
   let num1: f64 = match tokens [0].parse() { // Parsing the first number into floating
    // Tokens [0] means that we are accesing the first number
    Ok(n) => n,
    Err(_) => {
        println!("Invalid first number.");
        return;
    }
   };
   let operator = tokens[1]; // Operator position

   let num2: f64 = match tokens[2].parse() { // Parsing the second number into floating
    Ok(n) => n,
    Err(_) => {
        println!("Invalid second number.");
        return;
    }
   };
   
   let num3: Option<f64> = if tokens.len() == 5 {
    match tokens[4].parse() {
        Ok(n) => Some(n),
        Err(_) => {
            println!("Invalid third number.");
            return;
        }
    }
} else {
    None // No hay un tercer número
};
   // Match block will choose what to do based on the operator
   let result = match operator {
    "+" => Some(add(num1, num2, num3)),
    "-" => Some(subtract(num1, num2, num3)),
    "*" => Some(multiply(num1, num2, num3)),
    "/" => divide(num1, num2, num3),
    "%" => modulus(num1, num2, num3),
    _ => {
        println!("Invalid operator. Please use one of the following: +, -, *, /, %");
        return;
    }
};
// Output the result. :.2 means 2 decimal places
if let Some(res) = result {
    println!("Result: {:.2}", res);
}
}
// Function definitions for the operations, important to define them after the main function
fn add(a: f64, b: f64, c: Option<f64>) -> f64 { 
   match c {
    Some(c) => a + b + c,
    None => a + b,
}
}
fn subtract(a: f64, b: f64, c:Option<f64>) -> f64 { 
    match c {
        Some(c) => a - b - c,
        None => a - b,
}
}
fn multiply(a: f64, b: f64, c:Option<f64>) -> f64 {
    match c {
        Some(c) => a * b * c,
        None => a * b,
}}

fn divide(a: f64, b: f64, c: Option<f64>) -> Option<f64> {
    if b == 0.0 {
        println!("Error: Division by zero is not allowed.");
        return None;
    }
    match c {
        Some(c) => {
            if c == 0.0 {
                println!("Error: Division by zero is not allowed.");
                return None;
            }
            Some((a / b) / c)
        }
        None => Some(a / b),
    }
}

fn modulus(a: f64, b: f64, c: Option<f64>) -> Option<f64> {
    if b == 0.0 {
        println!("Error: Division by zero is not allowed.");
        return None;
    }
    match c {
        Some(c) => {
            if c == 0.0 {
                println!("Error: Division by zero is not allowed.");
                return None;
            }
            Some((((((a % b) + b) % b) % c) + c) % c)
        }
        None => Some(((a % b) + b) % b),
    }
}