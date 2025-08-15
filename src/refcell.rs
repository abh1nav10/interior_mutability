use std::cell::Cell;
use std::cell::UnsafeCell;

pub struct RefCell<T> {
    element: UnsafeCell<T>,
    tracker: Cell<RefState>,
}

#[derive(Copy, Clone)]
enum RefState {
    Unshared,
    Shared(usize),
    Exclusive,
}

pub struct Ref<'refcell, T> {
    value: &'refcell RefCell<T>,
}

pub struct RefMut<'refcell, T> {
    value: &'refcell RefCell<T>,
}

// impl<T> !Send for RefCell<T> {}
// impl<T> !Sync for RefCell<T> {}

impl<T> RefCell<T> {
    pub fn new(item: T) -> Self {
        Self {
            element: UnsafeCell::new(item),
            tracker: Cell::new(RefState::Unshared),
        }
    }

    pub fn borrow(&self) -> Option<Ref<'_, T>> {
        match self.tracker.get() {
            RefState::Unshared => {
                self.tracker.set(RefState::Shared(1));
                Some(Ref { value: self })
            }
            RefState::Shared(n) => {
                self.tracker.set(RefState::Shared(n + 1));
                Some(Ref { value: self })
            }
            RefState::Exclusive => None,
        }
    }

    pub fn borrow_mut(&self) -> Option<RefMut<'_, T>> {
        match self.tracker.get() {
            RefState::Unshared => {
                self.tracker.set(RefState::Exclusive);
                Some(RefMut { value: self })
            }
            _ => return None,
        }
    }
}

impl<T> Drop for Ref<'_, T> {
    fn drop(&mut self) {
        match self.value.tracker.get() {
            RefState::Unshared => unreachable!(),
            RefState::Shared(1) => self.value.tracker.set(RefState::Unshared),
            RefState::Shared(n) => {
                self.value.tracker.set(RefState::Shared(n - 1));
            }
            RefState::Exclusive => unreachable!(),
        }
    }
}

impl<T> Drop for RefMut<'_, T> {
    fn drop(&mut self) {
        match self.value.tracker.get() {
            RefState::Unshared => unreachable!(),
            RefState::Shared(_) => unreachable!(),
            RefState::Exclusive => {
                self.value.tracker.set(RefState::Unshared);
            }
        }
    }
}

impl<T> std::ops::Deref for Ref<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { &*self.value.element.get() }
    }
}

impl<T> std::ops::Deref for RefMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { &*self.value.element.get() }
    }
}

impl<T> std::ops::DerefMut for RefMut<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.value.element.get() }
    }
}
