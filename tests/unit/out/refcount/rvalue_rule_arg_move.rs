extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    Swappable,
    Default,
)]
#[memberwise(copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Elem >>)]
#[constructor(constructor_3, RvalueRef<Elem >)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub v: i32,
}
impl Elem {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Elem>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Elem>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec<Elem>> = Rc::new(RefCell::new(Vec::new()));
    v.with_mut(|__b0| {
        if 4_usize > (*__b0).capacity() as usize {
            let len_0 = (*__b0).len();
            (*__b0).reserve_exact(4_usize - len_0 as usize);
        }
    });
    object!(a, Elem::constructor_1(1));
    object!(b, Elem::constructor_1(2));
    {
        let mut __tmp_0 = { <RandomAccessIterator<Elem>>::from(v.decay().end()) };
        let __a2 = {
            let __v: Value<Elem> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Elem::constructor_3(__v.as_pointer(), RvalueRef::bind(a.as_pointer()));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        (*v.borrow_mut()).insert(__tmp_0.index(), __a2);
        (__tmp_0).clone()
    };
    match (
        { <RandomAccessIterator<Elem>>::from(v.decay().end()) },
        b.as_pointer(),
    ) {
        (mut __tmp_1, __tmp_2) => {
            let __a2 = copy_constructed(__tmp_2);
            (*v.borrow_mut()).insert(__tmp_1.index(), __a2);
            (__tmp_1).clone()
        }
    };
    let mut ok: bool = (((copies_0.with(|rc| *rc.borrow()) == 1)
        && (moves_1.with(|rc| *rc.borrow()) == 1))
        && ({ (*v.borrow())[0_usize].v } == 1))
        && ({ (*v.borrow())[1_usize].v } == 2);
    let mut pa: Ptr<Elem> = (a.as_pointer());
    printf!(
        b"%d %d %d\n",
        copies_0.with(|rc| *rc.borrow()),
        moves_1.with(|rc| *rc.borrow()),
        pa.with(|__s| __s.v)
    );
    return if ok { 0 } else { 1 };
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
