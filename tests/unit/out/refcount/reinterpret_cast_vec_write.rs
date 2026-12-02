extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let vec_: Value<Vec<u32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<u32> = Rc::new(RefCell::new(67305985_u32));
        {
            let __a1 = move_constructed(&__tmp_0.as_pointer());
            (*vec_.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_1: Value<u32> = Rc::new(RefCell::new(134678021_u32));
        {
            let __a1 = move_constructed(&__tmp_1.as_pointer());
            (*vec_.borrow_mut()).push(__a1)
        }
    });
    let mut bytes: Ptr<u8> = vec_.decay().reinterpret_cast::<u8>();
    assert!((((elem!(bytes, 0).read()) as i32) == 1));
    assert!((((elem!(bytes, 1).read()) as i32) == 2));
    assert!((((elem!(bytes, 2).read()) as i32) == 3));
    assert!((((elem!(bytes, 3).read()) as i32) == 4));
    assert!((((elem!(bytes, 4).read()) as i32) == 5));
    assert!((((elem!(bytes, 7).read()) as i32) == 8));
    elem!(bytes, 4).write(255_u8);
    assert!(({ (*vec_.borrow())[1_usize] } == 134678271_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
