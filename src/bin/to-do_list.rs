use std::io;
fn main(){
    let mut tasks = Vec::new();
    let mut input = String::new();
    loop{
        input.clear();
        println!("Add to To-Do List:");
        io::stdin().read_line(&mut input).unwrap();
        if input.trim() == "a" {
            break;
        } else {
            tasks.push(input.trim().to_string());
        }
    }
    println!("To-Do List:");
    for task in tasks {
        println!("{}",task);
    }
}