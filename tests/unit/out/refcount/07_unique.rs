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
    ({ (*u.upgrade().deref()).as_pointer() }).write(10);
    __return.write(u.with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let f: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<i32>>::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(8))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_f = std::mem::DropGuard::new(f.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ (*f.borrow()).as_pointer() }).write(9);
    let mut f_ptr1: Ptr<i32> = ({ (*f.borrow()).as_pointer() });
    f_ptr1.write(10);
    let mut f_ptr2: Ptr<i32> = ({ (*f.borrow()).as_pointer() });
    f_ptr2.write(11);
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*f.borrow_mut()) = (temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    let __value: Value<i32> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                        __value.as_pointer(),
                        (<RvalueRef<i32>>::bind(temporary!(
                            __tmp_2 = Rc::new(RefCell::new(9))
                        )),),
                    );
                    Some(__value)
                }))
            ))
            .with_mut(|__v: &mut Option<Value<i32>>| __v.take());
        }
    };
    {
        temporary!(__tmp_4: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*f.borrow_mut()) = (temporary!(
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
        }
    };
    assert!(((({ (*f.borrow()).as_pointer() }).read()) == 10));
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for i32 {
    fn construct_from(p: Ptr<i32>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write((args.read()));
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
