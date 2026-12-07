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
thread_local!(
    pub static moves_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, DefaultConstructible, Swappable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Buffer >>)]
#[constructor(constructor_3, RvalueRef<Buffer >)]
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
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Buffer>) {
        let o = o.as_pointer();
        field!(this, data).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, size).write(o.with(|__s| __s.size));
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 4) {
                'for_body: {
                    array_elem!(this, data, (*i.borrow()))
                        .write({ (array_elem!(o, data, (*i.borrow())).read()) });
                    array_elem!(o, data, (*i.borrow())).write(-1_i32);
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        field!(o, size).write(0);
        PrefixIncrement::prefix_increment((alive_0.with(|v| v.as_pointer())).bind_lvalue());
        PrefixIncrement::prefix_increment((moves_2.with(|v| v.as_pointer())).bind_lvalue());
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
impl MoveAssignable for Buffer {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<Buffer>) -> Ptr<Buffer> {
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
                    array_elem!(o, data, (*i.borrow())).write(-1_i32);
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        field!(o, size).write(0);
        PrefixIncrement::prefix_increment((moves_2.with(|v| v.as_pointer())).bind_lvalue());
        return (this).clone();
    }
}
pub fn make_3(__return: Ptr<Buffer>, mut size: i32) {
    object!(b, Buffer::constructor_1(size));
    Buffer::constructor_3(__return.clone(), RvalueRef::bind(b.as_pointer()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(a, Buffer::constructor_1(4));
        object!(b, Buffer::constructor_2(LvalueRef::bind(a.as_pointer())));
        assert!(
            ((alive_0.with(|rc| *rc.borrow()) == 2) && (copies_1.with(|rc| *rc.borrow()) == 1))
                && (moves_2.with(|rc| *rc.borrow()) == 0)
        );
        array_elem!(b.as_pointer(), data, 0).write(100);
        assert!(((array_elem!(a.as_pointer(), data, 0).read()) == 0));
        object!(c, Buffer::constructor_3(RvalueRef::bind(a.as_pointer())));
        assert!((alive_0.with(|rc| *rc.borrow()) == 3) && (moves_2.with(|rc| *rc.borrow()) == 1));
        assert!(
            ({ (*a.borrow()).size } == 0)
                && ((array_elem!(a.as_pointer(), data, 0).read()) == -1_i32)
        );
        assert!(
            ({ (*c.borrow()).size } == 4) && ((array_elem!(c.as_pointer(), data, 3).read()) == 3)
        );
        object!(d, Buffer, |d| ({ make_3(Ptr::clone(&d.clone()), 2,) }));
        assert!(({ (*d.borrow()).size } == 2) && (moves_2.with(|rc| *rc.borrow()) == 2));
        assign!(d = b);
        assert!(
            (({ (*d.borrow()).size } == 4)
                && ((array_elem!(d.as_pointer(), data, 0).read()) == 100))
                && (copies_1.with(|rc| *rc.borrow()) == 2)
        );
        assign!(d = RvalueRef(c));
        assert!(
            (((array_elem!(d.as_pointer(), data, 0).read()) == 0) && ({ (*c.borrow()).size } == 0))
                && (moves_2.with(|rc| *rc.borrow()) == 3)
        );
        assign!(d = RvalueRef(d));
        assert!(({ (*d.borrow()).size } == 4) && (moves_2.with(|rc| *rc.borrow()) == 3));
    }
    assert!((alive_0.with(|rc| *rc.borrow()) == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = alive_0.with(|_| ());
    let _ = copies_1.with(|_| ());
    let _ = moves_2.with(|_| ());
}
