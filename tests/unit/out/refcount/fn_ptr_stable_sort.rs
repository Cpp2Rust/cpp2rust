extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Memberwise,
    TriviallyCopyable,
    Default,
)]
#[memberwise(default_constructor)]
#[byte_size(8)]
pub struct Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: i32,
}
pub fn Compare_0(a: Ptr<Item>, b: Ptr<Item>) -> bool {
    return ({ a.with(|__s| __s.key) } < { b.with(|__s| __s.key) });
}
pub fn CompareDesc_1(a: Ptr<Item>, b: Ptr<Item>) -> bool {
    return ({ a.with(|__s| __s.key) } > { b.with(|__s| __s.key) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec<Item>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<Item> = Rc::new(RefCell::new(Item { key: 3, value: 30 }));
        {
            let __a1 = move_constructed(&(__tmp_0.as_pointer()));
            (*v.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_1: Value<Item> = Rc::new(RefCell::new(Item { key: 1, value: 10 }));
        {
            let __a1 = move_constructed(&(__tmp_1.as_pointer()));
            (*v.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_2: Value<Item> = Rc::new(RefCell::new(Item { key: 2, value: 20 }));
        {
            let __a1 = move_constructed(&(__tmp_2.as_pointer()));
            (*v.borrow_mut()).push(__a1)
        }
    });
    {
        let mut __tmp_3 = { v.decay().begin() };
        let __n = v.decay().end().iter_distance(&__tmp_3);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_3.iter_at(__x);
            let __b = __tmp_3.iter_at(__y);
            if Compare_0.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if Compare_0.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_3.iter_at(__i));
    };
    assert!(({ { (*v.borrow())[0_usize] }.key } == 1));
    assert!(({ { (*v.borrow())[1_usize] }.key } == 2));
    assert!(({ { (*v.borrow())[2_usize] }.key } == 3));
    {
        let mut __tmp_4 = { v.decay().begin() };
        let __n = v.decay().end().iter_distance(&__tmp_4);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_4.iter_at(__x);
            let __b = __tmp_4.iter_at(__y);
            if CompareDesc_1.call(__a.clone(), __b.clone()) {
                std::cmp::Ordering::Less
            } else if CompareDesc_1.call(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        reorder(__order, |__i| __tmp_4.iter_at(__i));
    };
    assert!(({ { (*v.borrow())[0_usize] }.key } == 3));
    assert!(({ { (*v.borrow())[1_usize] }.key } == 2));
    assert!(({ { (*v.borrow())[2_usize] }.key } == 1));
    assert!(({ (Compare_0)(v.decay().offset(2_usize), v.decay().offset(0_usize),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
