use crate::models::cat::Cat;
use crate::models::dog::Dog;
use crate::traits::describe::Describe;

pub fn start() {
    let cat = Cat {
        name: String::from("Whiskers"),
        age: 3,
    };

    println!("{}", cat.describe());

    let dog = Dog {
        name: String::from("Buddy"),
        breed: String::from("Golden Retriever"),
    };

    println!("{}", dog.describe());
    println!("{}", dog.bark());
}
