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
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultConstructible, Swappable)]
#[byte_size(20)]
pub struct Buffer {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub data: Box<[i32]>,
    #[offset(16)]
    pub size: i32,
}
impl ConstructibleFrom<(i32,)> for Buffer {
    fn constructor(this: Ptr<Self>, (mut size,): (i32,)) {
        field!(this, data).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, size).write(size);
        {
            let mut i: i32 = 0;
            'loop_: while (i < 4) {
                'for_body: {
                    array_elem!(this, data, i).write(if (i < size) { i } else { -1_i32 });
                }
                i.prefix_inc();
            }
        }
        (*alive_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl ConvertibleTo<Buffer> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Buffer {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Buffer as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Buffer> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Buffer {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Buffer as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Buffer> for RvalueRef<i32> {}
impl Destructible for Buffer {
    fn destroy(this: Ptr<Self>) {
        (*alive_0.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Buffer {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<Buffer>>,)) {
        let o = o.as_pointer();
        field!(this, data).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, size).write(o.with(|__s| __s.size));
        {
            let mut i: i32 = 0;
            'loop_: while (i < 4) {
                'for_body: {
                    array_elem!(this, data, i).write((array_elem!(o, data, i).read()));
                }
                i.prefix_inc();
            }
        }
        (*alive_0.with(Value::clone).borrow_mut()).prefix_inc();
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyConstructible for Buffer {}
impl ConvertibleTo<Buffer> for LvalueRef<Const<Buffer>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Buffer {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<Buffer>,)) {
        let o = o.as_pointer();
        field!(this, data).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, size).write(o.with(|__s| __s.size));
        {
            let mut i: i32 = 0;
            'loop_: while (i < 4) {
                'for_body: {
                    array_elem!(this, data, i).write((array_elem!(o, data, i).read()));
                    array_elem!(o, data, i).write(-1_i32);
                }
                i.prefix_inc();
            }
        }
        field!(o, size).write(0);
        (*alive_0.with(Value::clone).borrow_mut()).prefix_inc();
        (*moves_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveConstructible for Buffer {}
impl ConvertibleTo<Buffer> for RvalueRef<Buffer> {}
impl CopyAssignable for Buffer {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Buffer>>) -> Ptr<Buffer> {
        let o = o.as_pointer();
        if (this == (o)) {
            return (this).clone();
        }
        field!(this, size).write(o.with(|__s| __s.size));
        {
            let mut i: i32 = 0;
            'loop_: while (i < 4) {
                'for_body: {
                    array_elem!(this, data, i).write((array_elem!(o, data, i).read()));
                }
                i.prefix_inc();
            }
        }
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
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
            let mut i: i32 = 0;
            'loop_: while (i < 4) {
                'for_body: {
                    array_elem!(this, data, i).write((array_elem!(o, data, i).read()));
                    array_elem!(o, data, i).write(-1_i32);
                }
                i.prefix_inc();
            }
        }
        field!(o, size).write(0);
        (*moves_2.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
pub fn make_3(__return: Ptr<Buffer>, mut size: i32) {
    object!(b, Buffer, (i32,), (size,));
    ConvertibleTo::convert(<RvalueRef<Buffer>>::bind(b.as_pointer()), __return.clone());
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(a, Buffer, (i32,), (4,));
        object!(b, Buffer = <LvalueRef<Const<Buffer>>>::bind(a.as_pointer()));
        assert!(
            ((alive_0.with(|rc| *rc.borrow()) == 2) && (copies_1.with(|rc| *rc.borrow()) == 1))
                && (moves_2.with(|rc| *rc.borrow()) == 0)
        );
        array_elem!(b.as_pointer(), data, 0).write(100);
        assert!(((array_elem!(a.as_pointer(), data, 0).read()) == 0));
        object!(c, Buffer = <RvalueRef<Buffer>>::bind(a.as_pointer()));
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
