// this file contains the implementation of the reference counted type that uses the custom refcell
// type taken from refcell.rs file
use crate::refcell::{Ref, RefCell, RefMut};
use std::cell::Cell;
use std::marker::PhantomData;
use std::ptr::NonNull;

pub struct RcInner<T> {
    value: RefCell<T>,
    ref_count: Cell<usize>,
}

pub struct Rc<T> {
    reference: NonNull<RcInner<T>>,
    phantomdata: PhantomData<RcInner<T>>,
}

impl<T> Rc<T> {
    pub fn new(item: T) -> Self {
        let rc = Box::new(RcInner {
            value: RefCell::new(item),
            ref_count: Cell::new(1),
        });
        let new = NonNull::new(Box::into_raw(rc)).unwrap();
        Self {
            reference: new,
            phantomdata: PhantomData,
        }
    }

    pub fn get_ref(&self) -> Option<Ref<T>> {
        unsafe { (*self.reference.as_ptr()).value.borrow() }
    }

    pub fn get_mut(&self) -> Option<RefMut<T>> {
        unsafe { (*self.reference.as_ptr()).value.borrow_mut() }
    }
}
impl<T> Clone for Rc<T> {
    fn clone(&self) -> Self {
        unsafe {
            match (*self.reference.as_ptr()).ref_count.get() {
                0 => unreachable!(),
                n => {
                    (*self.reference.as_ptr()).ref_count.set(n + 1);
                }
            }
        }
        return Self {
            reference: self.reference, // does this mean a reference to the raw pointer or the
            // nonnull??
            phantomdata: PhantomData,
        };
    }
}

// to make sure that when the Rc gets dropped the ref_count goes down by 1 and when it reaches 0
// the Rc_Inner is dropped we implement the drop trait

impl<T> Drop for Rc<T> {
    fn drop(&mut self) {
        unsafe {
            match (*self.reference.as_ptr()).ref_count.get() {
                0 => unreachable!(),
                1 => {
                    println!("The Rc is no longer valid. It is being dropped!");
                    let _ = Box::from_raw(self.reference.as_ptr());
                }
                n => {
                    (*self.reference.as_ptr()).ref_count.set(n - 1);
                }
            }
        }
    }
}
