extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static g_0: Value<CxxVector<u8>> = {
        let __static: Value<CxxVector<u8>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<u8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Constructor::constructor((__v.as_pointer()), ((3_usize),));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                g_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn get_1() -> LvalueRef<CxxVector<u8>> {
    return LvalueRef::bind(g_0.with(|v| v.as_pointer()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    (CxxVector::element((({ get_1() }).as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .write(4_u8);
    let v: Value<Option<Value<CxxVector<u8>>>> = Rc::new(RefCell::new(
        ({
            let __p = Ptr::alloc(<CxxVector<u8>>::zero_init());
            Constructor::constructor((__p.clone()), ((3_usize),));
            __p
        })
        .to_owned_opt(),
    ));
    let _dtor_v = std::mem::DropGuard::new(v.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    (CxxVector::element(
        (({ (*v.borrow()).as_pointer().bind_lvalue() }).as_pointer()).bind_lvalue(),
        (2_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(5_u8);
    assert!(
        ((((CxxVector::element((({ get_1() }).as_pointer()).bind_lvalue(), (1_usize))
            .bind_lvalue())
        .as_pointer()
        .read()) as i32)
            == 4)
    );
    assert!(
        ((((CxxVector::element(
            (({ (*v.borrow()).as_pointer().bind_lvalue() }).as_pointer()).bind_lvalue(),
            (2_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read()) as i32)
            == 5)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = g_0.with(|_| ());
}
