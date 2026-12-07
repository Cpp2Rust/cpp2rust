extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Outer_RunInfo {
    #[offset(0)]
    pub block_idx: i32,
    #[offset(4)]
    pub num_extra_zero_runs: i32,
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub runs: CxxVector<Outer_RunInfo, CxxStdAllocator<Outer_RunInfo>>,
}
impl Outer {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Outer {
    fn default() -> Self {
        {
            Outer {
                runs: {
                    object!(__v, CxxVector<Outer_RunInfo , CxxStdAllocator<Outer_RunInfo > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let o: Value<Outer> = Rc::new(RefCell::new(<Outer>::default()));
    let info: Value<Outer_RunInfo> = Rc::new(RefCell::new(<Outer_RunInfo>::default()));
    (*info.borrow_mut()).block_idx = 1;
    (*info.borrow_mut()).num_extra_zero_runs = 2;
    CxxVector::push_back(
        (field_ptr!(o.as_pointer(), runs))
            .bind::<LvalueRef<CxxVector<Outer_RunInfo, CxxStdAllocator<Outer_RunInfo>>>>(),
        (info.as_pointer()).bind::<LvalueRef<Const<Outer_RunInfo>>>(),
    );
    assert!(
        (CxxVector::size(
            (field_ptr!(o.as_pointer(), runs))
                .bind::<LvalueRef<Const<CxxVector<Outer_RunInfo, CxxStdAllocator<Outer_RunInfo>>>>>(
                )
        ) == 1_usize)
    );
    assert!(
        (CxxVector::element(
            (field_ptr!(o.as_pointer(), runs))
                .bind::<LvalueRef<CxxVector<Outer_RunInfo, CxxStdAllocator<Outer_RunInfo>>>>(),
            0_usize
        )
        .with(|__s| __s.block_idx)
            == 1)
    );
    assert!(
        (CxxVector::element(
            (field_ptr!(o.as_pointer(), runs))
                .bind::<LvalueRef<CxxVector<Outer_RunInfo, CxxStdAllocator<Outer_RunInfo>>>>(),
            0_usize
        )
        .with(|__s| __s.num_extra_zero_runs)
            == 2)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
