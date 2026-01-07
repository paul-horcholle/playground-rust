pub struct Dog {
    pub name: String,
    pub breed: String,
}

impl Dog {
    pub fn bark(&self) -> String {
        format!("{} says Woof!", self.name)
    }
}

impl crate::traits::describe::Describe for Dog {
    fn describe(&self) -> String {
        format!("This is a {} named {}.", self.breed, self.name)
    }
}