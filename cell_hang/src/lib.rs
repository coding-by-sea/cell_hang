use std::cell::UnsafeCell;
use std::mem;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}


struct CellHang<T> {
    value: UnsafeCell<T>
}

impl <T> CellHang<T> {
    pub fn new(x: T) -> Self {
        Self {
            value: UnsafeCell::new(x)
        }
    }

    pub fn get(&self) -> T where T: Copy {
        // CellHang is not sync therefore only one thread can run get / set at a time
        unsafe {*self.value.get()}
    }

    pub fn set(&self, x: T) {
        // same as above plus CellHang doesn't give out reference
        unsafe {*self.value.get() = x};
    }

    pub fn replace(&self, x: T) -> T {
        // same as above
        unsafe {mem::replace(&mut *self.value.get(), x)}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = CellHang::new(0);
        assert_eq!(result.get(), 0);
        result.set(5);
        assert_eq!(result.get(), 5);
        result.replace(6);
        assert_eq!(result.get(), 6);
    }
}
