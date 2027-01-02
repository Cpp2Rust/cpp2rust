extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: i32,
}
pub fn Compare_0(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.key) } < { b.with(|__s| __s.key) });
}
pub fn CompareDesc_1(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.key) } > { b.with(|__s| __s.key) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, (CxxVector<Item>), |v| CxxVector::construct((v), ()));
    CxxVector::push_back((&mut v), (Item { key: 3, value: 30 }));
    CxxVector::push_back((&mut v), (Item { key: 1, value: 10 }));
    CxxVector::push_back((&mut v), (Item { key: 2, value: 20 }));
    stable_sort(
        ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(LvalueRef<Const<Item>>, LvalueRef<Const<Item>>) -> bool,
        >::new(Compare_0))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(((v).element((0_usize)).with(|__s| __s.key) == 1));
    assert!(((v).element((1_usize)).with(|__s| __s.key) == 2));
    assert!(((v).element((2_usize)).with(|__s| __s.key) == 3));
    stable_sort(
        ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(
            (FnPtr::<fn(LvalueRef<Const<Item>>, LvalueRef<Const<Item>>) -> bool>::new(
                CompareDesc_1,
            )),
        )))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(((v).element((0_usize)).with(|__s| __s.key) == 3));
    assert!(((v).element((1_usize)).with(|__s| __s.key) == 2));
    assert!(((v).element((2_usize)).with(|__s| __s.key) == 1));
    assert!(
        ({
            (Compare_0)(
                LvalueRef::bind((v).element((2_usize))),
                LvalueRef::bind((v).element((0_usize))),
            )
        })
    );
    return 0;
}
impl IsNothrowMoveConstructible for Item {
    type Type = TrueType;
}
impl IsCopyConstructible for Item {
    type Type = TrueType;
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
