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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Foo {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub w: i32,
}
impl Foo {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        { Foo { v: 0_i32, w: 7 } }
    }
}
pub fn test_0() {
    object!(v, (CxxVector<Foo>), |v| Constructor::construct(
        (v.clone()),
        ((2_usize),)
    ));
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 0)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.w)
                == 7))
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 0)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.w)
                == 7))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
impl Constructor<()> for Foo {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
