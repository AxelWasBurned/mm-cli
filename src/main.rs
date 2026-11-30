use mm_lib::{Task};

fn main() {
    let t: Task = Task::new(String::from("Hello"), String::from("World!"), 0);
    println!("{:?}", t);
}
