extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fn_0(v: Ptr<Vec<i32>>, v3: Vec<i32>) {
    let v3: Value<Vec<i32>> = Rc::new(RefCell::new(v3));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(20));
        MoveConstructible::push_moved(&v, __tmp_0.as_pointer())
    });
    let mut x: i32 = 0_i32;
    let v2: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    let mut v4: Ptr<Vec<i32>> = (v3.as_pointer());
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(0));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_1.as_pointer())
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(1));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_2.as_pointer())
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(3));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_3.as_pointer())
    });
    x = (index!(v, 2_usize).read());
    (*v2.borrow_mut())[0_usize] = 1;
    elem!(
        (if true { (v3.as_pointer()) } else { (v).clone() }).decay(),
        0_usize
    )
    .write(7);
    match ((v).clone(),) {
        (__tmp_4,) => {
            (*v2.borrow_mut()) = copy_constructed(__tmp_4);
        }
    };
    index!(v4, 1_usize).write(13);
    assert!((x == 6));
    assert!(((v.decay().read()) == 4));
    assert!(((index!(v, 1_usize).read()) == 5));
    assert!(((index!(v, 2_usize).read()) == 6));
    assert!(
        ({
            (({
                let __n = (*v.upgrade().deref()).len() - 1;
                v.decay().offset((__n) as isize)
            }
            .read())
                == 20)
        })
    );
    assert!(({ (*v2.borrow())[0_usize] } == 4));
    assert!(({ (*v2.borrow())[1_usize] } == 5));
    assert!(({ (*v2.borrow())[2_usize] } == 6));
    assert!(({ (*v3.borrow())[0_usize] } == 7));
    assert!(({ (*v3.borrow())[1_usize] } == 13));
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(20));
        MoveConstructible::push_moved(&v, __tmp_5.as_pointer())
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    let v2: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_6: Value<i32> = Rc::new(RefCell::new(4));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_6.as_pointer())
    });
    ({
        let __tmp_7: Value<i32> = Rc::new(RefCell::new(5));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_7.as_pointer())
    });
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(6));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_8.as_pointer())
    });
    ({
        let __tmp_9: Value<i32> = Rc::new(RefCell::new(8));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_9.as_pointer())
    });
    ({
        let __tmp_10: Value<i32> = Rc::new(RefCell::new(9));
        MoveConstructible::push_moved(&v2.as_pointer(), __tmp_10.as_pointer())
    });
    ({ fn_0(v.as_pointer(), copy_constructed(v2.as_pointer())) });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
