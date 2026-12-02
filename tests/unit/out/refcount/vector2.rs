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
        {
            let __a1 = move_constructed(&__tmp_0.as_pointer());
            v.with_mut(|__v: &mut Vec<i32>| __v.push(__a1))
        }
    });
    let mut x: i32 = 0_i32;
    let mut v2: Vec<i32> = Vec::new();
    let mut v4: Ptr<Vec<i32>> = (v3.as_pointer());
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(0));
        {
            let __a1 = move_constructed(&__tmp_1.as_pointer());
            v2.push(__a1)
        }
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(1));
        {
            let __a1 = move_constructed(&__tmp_2.as_pointer());
            v2.push(__a1)
        }
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(3));
        {
            let __a1 = move_constructed(&__tmp_3.as_pointer());
            v2.push(__a1)
        }
    });
    x = (index!(v, 2_usize).read());
    v2[0_usize] = 1;
    elem!(
        (if true { (v3.as_pointer()) } else { (v).clone() }).decay(),
        0_usize
    )
    .write(7);
    {
        v2 = ({ (*v.upgrade().deref()).clone() });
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
    assert!((v2[0_usize] == 4));
    assert!((v2[1_usize] == 5));
    assert!((v2[2_usize] == 6));
    assert!(({ (*v3.borrow())[0_usize] } == 7));
    assert!(({ (*v3.borrow())[1_usize] } == 13));
    ({
        let __tmp_4: Value<i32> = Rc::new(RefCell::new(20));
        {
            let __a1 = move_constructed(&__tmp_4.as_pointer());
            v.with_mut(|__v: &mut Vec<i32>| __v.push(__a1))
        }
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    let mut v2: Vec<i32> = Vec::new();
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(4));
        {
            let __a1 = move_constructed(&__tmp_5.as_pointer());
            (*v.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_6: Value<i32> = Rc::new(RefCell::new(5));
        {
            let __a1 = move_constructed(&__tmp_6.as_pointer());
            (*v.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_7: Value<i32> = Rc::new(RefCell::new(6));
        {
            let __a1 = move_constructed(&__tmp_7.as_pointer());
            (*v.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(8));
        {
            let __a1 = move_constructed(&__tmp_8.as_pointer());
            v2.push(__a1)
        }
    });
    ({
        let __tmp_9: Value<i32> = Rc::new(RefCell::new(9));
        {
            let __a1 = move_constructed(&__tmp_9.as_pointer());
            v2.push(__a1)
        }
    });
    ({ fn_0(v.as_pointer(), v2.clone()) });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
