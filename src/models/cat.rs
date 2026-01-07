use crate::traits::describe::Describe;

pub struct Cat {
    pub name: String,
    pub age: u8,
}

impl Describe for Cat {
    fn describe(&self) -> String {
        format!("{} is {} years old.", self.name, self.age)
    }
}