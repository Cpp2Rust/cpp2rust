extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static alive_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copies_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    CppRecord, DefaultConstructible, MoveConstructible, MoveAssignable, Swappable, Conversions,
)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Buffer >>)]
#[byte_size(20)]
pub struct Buffer {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub data: Box<[i32]>,
    #[offset(16)]
    pub size: i32,
}
impl Buffer {
    pub fn constructor_1(this: Ptr<Self>, mut size: i32) {
        field!(this, data).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, size).write(size);
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 4) {
                'for_body: {
                    array_elem!(this, data, (*i.borrow())).write({
                        if ((*i.borrow()) < size) {
                            (*i.borrow())
                        } else {
                            -1_i32
                        }
                    });
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        PrefixIncrement::prefix_increment((alive_0.with(|v| v.as_pointer())).bind_lvalue());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Buffer>>) {
        let o = o.as_pointer();
        field!(this, data).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, size).write(o.with(|__s| __s.size));
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 4) {
                'for_body: {
                    array_elem!(this, data, (*i.borrow()))
                        .write({ (array_elem!(o, data, (*i.borrow())).read()) });
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        PrefixIncrement::prefix_increment((alive_0.with(|v| v.as_pointer())).bind_lvalue());
        PrefixIncrement::prefix_increment((copies_1.with(|v| v.as_pointer())).bind_lvalue());
    }
}
impl Destructible for Buffer {
    fn destroy(this: Ptr<Self>) {
        PrefixDecrement::prefix_decrement((alive_0.with(|v| v.as_pointer())).bind_lvalue());
    }
}
impl CopyAssignable for Buffer {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Buffer>>) -> Ptr<Buffer> {
        let o = o.as_pointer();
        if (this == (o)) {
            return (this).clone();
        }
        field!(this, size).write(o.with(|__s| __s.size));
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 4) {
                'for_body: {
                    array_elem!(this, data, (*i.borrow()))
                        .write({ (array_elem!(o, data, (*i.borrow())).read()) });
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        PrefixIncrement::prefix_increment((copies_1.with(|v| v.as_pointer())).bind_lvalue());
        return (this).clone();
    }
}
pub fn sum_2(b: Ptr<Buffer>) -> i32 {
    let mut s: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ({ (*i.borrow()) } < { b.with(|__s| __s.size) }) {
            'for_body: {
                s += (array_elem!(b, data, (*i.borrow())).read());
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(a, Buffer::constructor_1(4));
        object!(b, Buffer::constructor_2(LvalueRef::bind(a.as_pointer())));
        assert!((alive_0.with(|rc| *rc.borrow()) == 2) && (copies_1.with(|rc| *rc.borrow()) == 1));
        array_elem!(b.as_pointer(), data, 0).write(100);
        assert!(((array_elem!(a.as_pointer(), data, 0).read()) == 0));
        object!(c, Buffer::constructor_1(2));
        assign!(c = a);
        assert!(
            ({ (*c.borrow()).size } == 4) && ((array_elem!(c.as_pointer(), data, 3).read()) == 3)
        );
        assert!((alive_0.with(|rc| *rc.borrow()) == 3) && (copies_1.with(|rc| *rc.borrow()) == 2));
        assign!(c = c);
        assert!((copies_1.with(|rc| *rc.borrow()) == 2));
        assert!((({ sum_2(a.as_pointer(),) }) == 6));
        assert!((({ sum_2(b.as_pointer(),) }) == 106));
        object!(d, Buffer::constructor_2(LvalueRef::bind(a.as_pointer())));
        assert!((alive_0.with(|rc| *rc.borrow()) == 4) && (copies_1.with(|rc| *rc.borrow()) == 3));
        assert!(
            ({ (*a.borrow()).size } == 4) && ((array_elem!(a.as_pointer(), data, 3).read()) == 3)
        );
        assign!(d = b);
        assert!((copies_1.with(|rc| *rc.borrow()) == 4));
        assert!(
            ((array_elem!(b.as_pointer(), data, 0).read()) == 100)
                && ((array_elem!(d.as_pointer(), data, 0).read()) == 100)
        );
    }
    assert!((alive_0.with(|rc| *rc.borrow()) == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = alive_0.with(|_| ());
    let _ = copies_1.with(|_| ());
}
