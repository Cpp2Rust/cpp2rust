extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub v: Vec<i32>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        { Holder { v: Vec::new() } }
    }
}
pub fn write_through_0(mut p: Ptr<i32>) {
    p.write(42);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(10));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_0.as_pointer())
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(20));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_1.as_pointer())
    });
    let mut p: Ptr<Vec<i32>> = (v.as_pointer());
    let mut a: i32 = (index!(p, 0_usize).read());
    index!(p, 1_usize).write(30);
    let h: Value<Holder> = Rc::new(RefCell::new(<Holder>::default()));
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(40));
        MoveConstructible::push_moved(
            &field_ref!(h.as_pointer(), v).as_pointer(),
            __tmp_2.as_pointer(),
        )
    });
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(50));
        MoveConstructible::push_moved(
            &field_ref!(h.as_pointer(), v).as_pointer(),
            __tmp_3.as_pointer(),
        )
    });
    let mut hp: Ptr<Holder> = (h.as_pointer());
    let mut b: i32 = (vec_elem!((hp), v, 0_usize).read());
    vec_elem!((hp), v, 1_usize).write(60);
    assert!((a == 10));
    assert!(((index!(p, 1_usize).read()) == 30));
    assert!((b == 40));
    assert!(((vec_elem!((hp), v, 1_usize).read()) == 60));
    ({
        write_through_0({
            ({
                if 0_usize >= (*p.upgrade().deref()).len() {
                    panic!("out of bounds access")
                }
                p.decay().offset((0_usize) as isize)
            })
        })
    });
    assert!(((index!(p, 0_usize).read()) == 42));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
