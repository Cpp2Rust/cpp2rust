extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fn_0(__return: Ptr<Option<Value<i32>>>, u: ParameterObject<Option<Value<i32>>>) {
    let u = u.as_pointer();
    ({ (*u.upgrade().deref()).as_pointer().bind_lvalue() })
        .as_pointer()
        .write(10);
    __return.write(u.with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let f: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(8)))));
    let _dtor_f = std::mem::DropGuard::new(f.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ (*f.borrow()).as_pointer().bind_lvalue() })
        .as_pointer()
        .write(9);
    let mut f_ptr1: Ptr<i32> = ({ (*f.borrow()).as_pointer() });
    f_ptr1.write(10);
    let mut f_ptr2: Ptr<i32> = (({ (*f.borrow()).as_pointer().bind_lvalue() }).as_pointer());
    f_ptr2.write(11);
    {
        temporary!(__tmp_1: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (f.as_pointer(),) {
            (__tmp_0,) => {
                let __value =
                    (temporary!(__tmp_1 = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(9)))))))
                        .with_mut(|__v: &mut Option<Value<i32>>| __v.take());
                (__tmp_0).write(__value);
                ((__tmp_0).clone()).bind_lvalue()
            }
        }
    };
    {
        temporary!(__tmp_4: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (f.as_pointer(),) {
            (__tmp_2,) => {
                let __value = (temporary!(
                    __tmp_3,
                    ({
                        temporary!(__tmp_4 = Rc::new(RefCell::new((*f.borrow_mut()).take())));
                        fn_0(
                            __tmp_3.as_pointer(),
                            ParameterObject::bind(__tmp_4.as_pointer()),
                        )
                    })
                ))
                .with_mut(|__v: &mut Option<Value<i32>>| __v.take());
                (__tmp_2).write(__value);
                ((__tmp_2).clone()).bind_lvalue()
            }
        }
    };
    assert!(
        ((({ (*f.borrow()).as_pointer().bind_lvalue() })
            .as_pointer()
            .read())
            == 10)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
