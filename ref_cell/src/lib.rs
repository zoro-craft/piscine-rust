use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug)]
pub struct Tracker {
    pub messages: RefCell<Vec<String>>,
    value: Cell<usize>,
    max: usize,
}

impl Tracker {
    pub fn new(max: usize) -> Self {
        Tracker {
            messages: RefCell::new(Vec::new()),
            value: Cell::new(0),
            max,
        }
    }

    pub fn set_value<T>(&self, value: &Rc<T>) {
        let references = Rc::strong_count(value);
        if references > self.max {
            self.messages
                .borrow_mut()
                .push(String::from("Error: You can't go over your quota!"));
            return;
        }

        self.value.set(references);
        let percentage = references * 100 / self.max;
        if percentage > 70 {
            self.messages.borrow_mut().push(format!(
                "Warning: You have used up over {}% of your quota!",
                percentage
            ));
        }
    }

    pub fn peek<T>(&self, value: &Rc<T>) {
        let percentage = Rc::strong_count(value) * 100 / self.max;
        self.messages.borrow_mut().push(format!(
            "Info: This value would use {}% of your quota",
            percentage
        ));
    }
}
