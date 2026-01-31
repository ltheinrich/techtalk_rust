#![allow(unused)]
use crate::List::{Cons, Nil};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}

impl List {
    fn tail(&self) -> Option<&RefCell<Rc<List>>> {
        match self {
            Cons(_, item) => Some(item),
            Nil => None,
        }
    }
}

impl Drop for List {
    fn drop(&mut self) {
        match self {
            Cons(i, _) => {
                println!("Dropping {i}");
            }
            Nil => {
                println!("Dropping Nil");
            }
        };
    }
}

fn main() {
    let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));
    let b = Rc::new(Cons(10, RefCell::new(a.clone())));

    if let Some(link) = a.tail() {
        *link.borrow_mut() = Rc::clone(&b);
    }
}
