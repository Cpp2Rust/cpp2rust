extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Flag = bool;
pub const Flag_FLAG_OFF: Flag = false;
pub const Flag_FLAG_ON: Flag = true;
pub type Small = u8;
pub const Small_SMALL_ZERO: Small = 0;
pub const Small_SMALL_MAX: Small = 255;
pub type Signed = i8;
pub const Signed_SIGNED_MIN: Signed = -128;
pub const Signed_SIGNED_ONE: Signed = 1;
pub type Wide = i64;
pub const Wide_WIDE_NEG: Wide = -1;
pub const Wide_WIDE_BIG: Wide = 1099511627776;
pub type Sized = u16;
pub const Sized_SIZED_A: Sized = 1;
pub const Sized_SIZED_B: Sized = 65535;
pub type Scoped = i8;
pub const Scoped_NEG: Scoped = -2;
pub const Scoped_POS: Scoped = 2;
pub type Empty = bool;
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct HoldsEmpty {
    #[offset(0)]
    pub e: Empty,
}
impl DefaultConstructible for HoldsEmpty {
    fn default_constructor(this: &Ptr<Self>) {
        {
            HoldsEmptyImpl::construct_1(this);
        }
    }
}
impl Default for HoldsEmpty {
    fn default() -> Self {
        {
            HoldsEmpty {
                e: <Empty>::default(),
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut flag: Flag = Flag_FLAG_ON;
    assert!(flag);
    assert!(!(Flag_FLAG_OFF));
    flag = Flag_FLAG_OFF;
    assert!(((flag as i32) == (Flag_FLAG_OFF as i32)));
    let mut b: bool = flag;
    assert!(((b as i32) == (false as i32)));
    let mut s: Small = Small_SMALL_MAX;
    assert!(((s as i32) == 255));
    assert!((::std::mem::size_of::<Small>() == 1_usize));
    s = Small_SMALL_ZERO;
    assert!((((s as i32) + 1) == 1));
    let mut sg: Signed = Signed_SIGNED_MIN;
    assert!(((sg as i32) == -128_i32));
    assert!(((sg as i32) < (Signed_SIGNED_ONE as i32)));
    let mut w: Wide = Wide_WIDE_BIG;
    assert!(((w as i64) == (1_i64 << 40)));
    assert!((::std::mem::size_of::<Wide>() == 8_usize));
    assert!(((Wide_WIDE_NEG as i64) < 0_i64));
    let mut z: Sized = Sized_SIZED_B;
    assert!(((z as i32) == 65535));
    assert!((::std::mem::size_of::<Sized>() == 2_usize));
    assert!((((Sized_SIZED_A as i32) + 1) == 2));
    let mut sc: Scoped = Scoped_NEG;
    assert!(((sc as i32) == -2_i32));
    assert!((((Scoped_POS as i8) as i32) == 2));
    let he: Value<HoldsEmpty> = Rc::new(RefCell::new(<HoldsEmpty>::zero_init()));
    HoldsEmptyImpl::construct_1(&he.as_pointer());
    assert!(!({ (*he.borrow()).e }));
    let mut ev: Empty = <Empty>::default();
    assert!(((ev as i32) == ({ (*he.borrow()).e } as i32)));
    return 0;
}
pub trait HoldsEmptyImpl {
    fn construct_1(&self);
}
impl HoldsEmptyImpl for Ptr<HoldsEmpty> {
    fn construct_1(&self) {
        field!((*self), e).write(<Empty>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
