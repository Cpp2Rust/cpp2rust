extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub val: Option<Value<i32>>,
}
impl Holder {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        field!(this, val)
            .write(field!(_a0, val).with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, val).write(None);
    }
}
pub fn read_val_0(mut h: Ptr<Holder>) -> i32 {
    return ((h.with(|__s| __s.val.clone())).as_pointer().read());
}
pub fn write_val_1(mut h: Ptr<Holder>, mut v: i32) {
    (h.with(|__s| __s.val.clone())).as_pointer().write(v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(h, Holder::constructor_1());
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ((*h.borrow_mut()).val) = (temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    let __value: Value<i32> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                        __value.as_pointer(),
                        (<RvalueRef<i32>>::bind(temporary!(
                            __tmp_1 = Rc::new(RefCell::new(10))
                        )),),
                    );
                    Some(__value)
                }))
            ))
            .with_mut(|__v: &mut Option<Value<i32>>| __v.take());
        }
    };
    ({ write_val_1((h.as_pointer()), 42) });
    assert!((({ read_val_0((h.as_pointer()),) }) == 42));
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
