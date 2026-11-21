use std::rc::Rc;

pub struct Description {
    name: String,
    description: String,
}

impl Description {
    pub fn desc(&self) -> &str {
        &self.description
    }
    pub fn name(&self) -> &str {
        &self.name
    }
}

pub type DescRef = Rc<Description>;

pub trait Described {
    fn get_desc(&self) -> Option<&str>;
    fn get_name(&self) -> Option<&str>;
}

pub trait DescriptionTable {
    fn get_description(&self) -> &Description;
}

impl<T: DescriptionTable> Described for T {
    fn get_desc(&self) -> Option<&str> {
        Some(self.get_description().desc())
    }

    fn get_name(&self) -> Option<&str> {
        Some(self.get_description().name())
    }
}
