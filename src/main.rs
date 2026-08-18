use std::io;
fn main(){
    let mut tasks = Vec::new();
    let mut input = String::new();
    println!("Add to To-Do List(Type 'a' to print list and 'b' to delete an input):");
    loop{
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        if input.trim() == "a" {
            break;
        } else if input.trim() == "b" {
            let x = tasks.len();
            let mut inputt = String::new();
            println!("Enter task number to be removed:");
            io::stdin().read_line(&mut inputt).unwrap();
            let inputtt: usize = inputt.trim().parse().unwrap();
            if x == 0 || x > inputtt + 1 {
                println!("Invalid Index");
            }else {
                tasks.remove(inputtt - 1);
            }
            println!("Provide input to keep adding to the list, 'a' to print or 'b' to delete input");
        }
        else {
            tasks.push(input.trim().to_string());
        }
    }
    println!("To-Do List:");
    for (index,task) in tasks.iter().enumerate() {
        println!("{}-{}", index +1, task);
    }
}