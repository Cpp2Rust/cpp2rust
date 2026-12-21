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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Outer_RunInfo {
    #[offset(0)]
    pub block_idx: i32,
    #[offset(4)]
    pub num_extra_zero_runs: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub runs: CxxVector<Outer_RunInfo>,
}
impl Outer {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, runs)),
            ((field_ptr!(_a0, runs)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, runs)), ());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(o, Outer::constructor_1());
    let info: Value<Outer_RunInfo> = Rc::new(RefCell::new(<Outer_RunInfo>::default()));
    (*info.borrow_mut()).block_idx = 1;
    (*info.borrow_mut()).num_extra_zero_runs = 2;
    CxxVector::push_back(
        (field_ptr!(o.as_pointer(), runs)).bind_lvalue(),
        (info.as_pointer()).bind_lvalue_const(),
    );
    assert!((CxxVector::size((field_ptr!(o.as_pointer(), runs)).bind_lvalue_const()) == 1_usize));
    assert!(
        ((CxxVector::element((field_ptr!(o.as_pointer(), runs)).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.block_idx)
            == 1)
    );
    assert!(
        ((CxxVector::element((field_ptr!(o.as_pointer(), runs)).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.num_extra_zero_runs)
            == 2)
    );
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Outer_RunInfo {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Outer_RunInfo {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
