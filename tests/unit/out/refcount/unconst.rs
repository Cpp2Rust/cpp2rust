extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn set_0(r: LvalueRef<i32>) {
    let r = r.as_pointer();
    r.write(7);
}
pub fn set_through_1(v: LvalueRef<Const<i32>>) {
    let v = v.as_pointer();
    ({ set_0(LvalueRef::bind((v).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct Object {
    #[offset(0)]
    pub f: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub a: Box<[i32]>,
}
pub fn set_eleven_2(r: LvalueRef<Const<i32>>) {
    let r = r.as_pointer();
    r.write(11);
}
pub fn test_writes_through_const_3() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let c: Ptr<i32> = x.as_pointer();
    let m: Ptr<i32> = (c).clone();
    m.write(2);
    assert!(({ ((c.read()) == 2) && ((*x.borrow()) == 2) }));
    let u: Ptr<u32> = c.reinterpret_cast::<u32>();
    u.write(3_u32);
    assert!(({ ((*x.borrow()) == 3) }));
    ({ set_eleven_2(LvalueRef::bind(x.as_pointer())) });
    assert!(({ ((*x.borrow()) == 11) }));
    let s: Value<Object> = Rc::new(RefCell::new(Object {
        f: 1,
        a: Box::<[_]>::from([2, 3]),
    }));
    let cs: Ptr<Object> = s.as_pointer();
    let ms: Ptr<Object> = (cs).clone();
    field!(ms, f).write(4);
    array_elem!(cs, a, 1).write(5);
    assert!((({ (*s.borrow()).f } == 4) && ((array_elem!(s.as_pointer(), a, 1).read()) == 5)));
    let ca: Ptr<i32> = array_field_ptr!(s.as_pointer(), a);
    let ma: Ptr<i32> = (ca).clone();
    elem!(ma, 0).write(6);
    assert!(((array_elem!(s.as_pointer(), a, 0).read()) == 6));
    let mut p: Ptr<i32> = (x.as_pointer());
    let d: Ptr<i32> = (p).clone();
    d.write(12);
    let mut q: Ptr<i32> = (c).clone();
    q.write(13);
    let mut w: Ptr<i32> = (q).clone();
    {
        w.with_mut(|__v| *__v = *__v + 1)
    };
    {
        elem!(q, 0).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*x.borrow()) == 15) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let mut p: Ptr<i32> = (a.as_pointer());
    let mut q: Ptr<i32> = (<AnyPtr>::from_int((p).to_any().to_int())).reinterpret_cast::<i32>();
    assert!(({ (p).clone() } == { (q).clone() }));
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let cr: Ptr<i32> = v.as_pointer();
    ({ set_0(LvalueRef::bind((cr).clone())) });
    assert!(({ ((*v.borrow()) == 7) }));
    (*v.borrow_mut()) = 0;
    ({ set_through_1(LvalueRef::bind(v.as_pointer())) });
    assert!(({ ((*v.borrow()) == 7) }));
    ({ test_writes_through_const_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
