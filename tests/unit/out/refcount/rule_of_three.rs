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
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(20)]
pub struct Buffer {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub data: Box<[i32]>,
    #[offset(16)]
    pub size: i32,
}
impl Destructible for Buffer {
    fn destroy(this: &Ptr<Self>) {
        (*alive_0.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
impl CopyConstructible for Buffer {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<Buffer>) {
        field!((*this), data).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!((*this), size).write(o.with(|__s| __s.size));
        {
            let mut i: i32 = 0;
            'loop_: while (i < 4) {
                'for_body: {
                    array_elem!((*this), data, i).write((array_elem!(o, data, i).read()));
                }
                i.prefix_inc();
            }
        }
        (*alive_0.with(Value::clone).borrow_mut()).prefix_inc();
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Buffer {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<Buffer>) -> Ptr<Buffer> {
        if ((*this) == (o)) {
            return (*this).clone();
        }
        field!((*this), size).write(o.with(|__s| __s.size));
        {
            let mut i: i32 = 0;
            'loop_: while (i < 4) {
                'for_body: {
                    array_elem!((*this), data, i).write((array_elem!(o, data, i).read()));
                }
                i.prefix_inc();
            }
        }
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
        return (*this).clone();
    }
}
impl Clone for Buffer {
    fn clone(&self) -> Self {
        let __src: Value<Buffer> = Rc::new(RefCell::new(Buffer {
            data: self.data.clone(),
            size: self.size.clone(),
        }));
        let __v: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl Default for Buffer {
    fn default() -> Self {
        { <Buffer>::zero_init() }
    }
}
pub fn sum_2(b: Ptr<Buffer>) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ({ i } < { b.with(|__s| __s.size) }) {
            'for_body: {
                s += (array_elem!(b, data, i).read());
            }
            i.prefix_inc();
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
        let a: Value<Buffer> = Rc::new(RefCell::new({
            let __v: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
            BufferImpl::construct(&__v.as_pointer(), { 4 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        let _dtor_a =
            std::mem::DropGuard::new(a.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
        let b: Value<Buffer> = Rc::new(RefCell::new({
            let __v: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
            CopyConstructible::copy_constructor(&__v.as_pointer(), { a.as_pointer() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        let _dtor_b =
            std::mem::DropGuard::new(b.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
        assert!((alive_0.with(|rc| *rc.borrow()) == 2) && (copies_1.with(|rc| *rc.borrow()) == 1));
        array_elem!(b.as_pointer(), data, 0).write(100);
        assert!(((array_elem!(a.as_pointer(), data, 0).read()) == 0));
        let c: Value<Buffer> = Rc::new(RefCell::new({
            let __v: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
            BufferImpl::construct(&__v.as_pointer(), { 2 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        let _dtor_c =
            std::mem::DropGuard::new(c.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
        ({ CopyAssignable::copy_assign(&c.as_pointer(), a.as_pointer()) });
        assert!(
            ({ (*c.borrow()).size } == 4) && ((array_elem!(c.as_pointer(), data, 3).read()) == 3)
        );
        assert!((alive_0.with(|rc| *rc.borrow()) == 3) && (copies_1.with(|rc| *rc.borrow()) == 2));
        ({ CopyAssignable::copy_assign(&c.as_pointer(), c.as_pointer()) });
        assert!((copies_1.with(|rc| *rc.borrow()) == 2));
        assert!((({ sum_2(a.as_pointer(),) }) == 6));
        assert!((({ sum_2(b.as_pointer(),) }) == 106));
        let d: Value<Buffer> = Rc::new(RefCell::new({
            let __v: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
            CopyConstructible::copy_constructor(&__v.as_pointer(), { a.as_pointer() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        let _dtor_d =
            std::mem::DropGuard::new(d.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
        assert!((alive_0.with(|rc| *rc.borrow()) == 4) && (copies_1.with(|rc| *rc.borrow()) == 3));
        assert!(
            ({ (*a.borrow()).size } == 4) && ((array_elem!(a.as_pointer(), data, 3).read()) == 3)
        );
        ({ CopyAssignable::copy_assign(&d.as_pointer(), b.as_pointer()) });
        assert!((copies_1.with(|rc| *rc.borrow()) == 4));
        assert!(
            ((array_elem!(b.as_pointer(), data, 0).read()) == 100)
                && ((array_elem!(d.as_pointer(), data, 0).read()) == 100)
        );
    }
    assert!((alive_0.with(|rc| *rc.borrow()) == 0));
    return 0;
}
pub trait BufferImpl {
    fn construct(&self, size: i32);
}
impl BufferImpl for Ptr<Buffer> {
    fn construct(&self, mut size: i32) {
        field!((*self), data).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!((*self), size).write(size);
        {
            let mut i: i32 = 0;
            'loop_: while (i < 4) {
                'for_body: {
                    array_elem!((*self), data, i).write(if (i < size) { i } else { -1_i32 });
                }
                i.prefix_inc();
            }
        }
        (*alive_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = alive_0.with(|_| ());
    let _ = copies_1.with(|_| ());
}
