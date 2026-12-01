use std::rc::Rc;

use ref_cell::*;

fn main() {
    let v = Rc::new(1);
    let track = Tracker::new(10);

    let _v = Rc::clone(&v);
    let _v = Rc::clone(&v);
    let _v = Rc::clone(&v);

    track.peek(&v);

    let _v = Rc::clone(&v);
    let _v = Rc::clone(&v);
    let _v = Rc::clone(&v);
    let _v = Rc::clone(&v);

    track.set_value(&v);

    let _v = Rc::clone(&v);
    let _v = Rc::clone(&v);

    track.set_value(&v);

    let _v = Rc::clone(&v);

    track.peek(&v);
    track.set_value(&v);

    track
        .messages
        .borrow()
        .iter()
        .for_each(|msg| println!("{}", msg));
}
