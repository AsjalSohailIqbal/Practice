use std::io;

fn main {
    let mut input1 = String::new();
    println!("Enter first number:");
    io::stdin().read_line(&mut input1).unwrap();
    
    let number1: f64 = input.trim().parse().unwrap();
    
    let mut operator = String::new();
    println!("Enter operator (+, -, *, /):");
    io::stdin().read_line(&mut operator).unwrap();
    let operator = operator.trim();

    let mut input2 = String::new();
    println!("Enter second number:");
    io::stdin().read_line(&mut input2).unwrap();

    let number2: f64 = input2.trim().parse().unwrap();

    println!("First number: {}",number1);
    println!("Operator: {}", operator);
    println!("Second number: {}", number2);
    
    if operator == "+" {
        println!("Answer:{}", number1 + number2);
    } else if operator == "-" {
        println!("Answer:{}", number1 - number2);
    } else if operator == "*" {
        println!("Answer:{}", number1 * number2);
    } else if operator == "/" {
        if number2 == 0 {
            println!("Can not divide by zero!")
        }else {
            println!("Answer:{}", number1 / number2);
        }
    }else {
        println!("Invalid Operator");
    }
}


/* 
use std::io;
fn main(){
    
    let mut input1 = String::new();
    println!("Enter first number:");
    io::stdin().read_line(&mut input1).unwrap();
    let num1 : f64 = input1.trim().parse().unwrap();

    let mut operator = String::new();
    println!("Enter operator:");
    io::stdin().read_line(&mut operator).unwrap();
    let operator = operator.trim();

    let mut input2 = String::new();
    println!("Enter second number:");
    io::stdin().read_line(&mut input2).unwrap();
    let num2 : f64 = input2.trim().parse().unwrap();

    match operator {
        "+" => println!("Answer={}", num1 + num2),
        "-" => println!("Answer={}", num1 - num2),
        "*" => println!("Answer={}", num1 * num2),
        "/" => if num2 == 0.0 {
                println!("Can not divide by zero!");
           } else {
            println!("Answer={}", num1 / num2);
        }
        _ => println!("Invalid Operator!")
    }
}*/