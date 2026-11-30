extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(16)]
pub struct record {
    #[offset(0)]
    pub code: u16,
    #[offset(2)]
    pub lo: u16,
    #[offset(4)]
    pub hi: u32,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(8)]
    pub pad: Box<[i8]>,
}
impl Default for record {
    fn default() -> Self {
        {
            record {
                code: 0_u16,
                lo: 0_u16,
                hi: 0_u32,
                pad: (0..8).map(|_| 0_i8).collect::<Box<[i8]>>(),
            }
        }
    }
}
#[derive(
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    ByteRepr,
    Clone,
    ZeroInitialization,
)]
#[byte_size(128)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(128)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn h(this: Ptr<Self>) -> Ptr<record> {
        this.reinterpret_cast()
    }
    pub fn raw_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
impl Default for anon_0 {
    fn default() -> Self {
        anon_0 {
            __bytes: Box::from([0u8; 128]),
        }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(128)]
pub struct Container {
    #[offset(0)]
    #[byte_size(128)]
    pub view: anon_0,
}
pub fn fill_1(mut out: AnyPtr, mut cap: usize) {
    let src: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([0_u8; 16])));
    (*src.borrow_mut())[(0) as usize] = 2_u8;
    (*src.borrow_mut())[(1) as usize] = 0_u8;
    (*src.borrow_mut())[(2) as usize] = 0_u8;
    (*src.borrow_mut())[(3) as usize] = 80_u8;
    (*src.borrow_mut())[(4) as usize] = 127_u8;
    (*src.borrow_mut())[(5) as usize] = 0_u8;
    (*src.borrow_mut())[(6) as usize] = 0_u8;
    (*src.borrow_mut())[(7) as usize] = 1_u8;
    let mut n: usize = (if (::std::mem::size_of::<[u8; 16]>() < cap) {
        (::std::mem::size_of::<[u8; 16]>() as u64)
    } else {
        (cap as u64)
    } as usize);
    {
        out.memcpy(&(src.decay()).to_any(), n);
        (out).clone()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<Container> = <Value<Container>>::default();
    {
        let mut __tmp_0 = { (c.as_pointer()).to_any() };
        __tmp_0.memset((0) as u8, 128usize);
        (__tmp_0).clone()
    };
    ({ fill_1((field_ptr!(c.as_pointer(), view)).to_any(), 128usize) });
    assert!(((anon_0::h(field_ptr!(c.as_pointer(), view)).with(|__s| __s.code) as i32) == 2));
    assert!(
        (((elem!(
            ((field_ptr!(anon_0::h(field_ptr!(c.as_pointer(), view)), lo))
                .reinterpret_cast::<u8>()),
            0
        )
        .read()) as i32)
            == 0)
    );
    assert!(
        (((elem!(
            ((field_ptr!(anon_0::h(field_ptr!(c.as_pointer(), view)), lo))
                .reinterpret_cast::<u8>()),
            1
        )
        .read()) as i32)
            == 80)
    );
    assert!((((elem!(anon_0::raw_(field_ptr!(c.as_pointer(), view)), 0).read()) as i32) == 2));
    assert!(
        ((((elem!(anon_0::raw_(field_ptr!(c.as_pointer(), view)), 3).read()) as u8) as i32) == 80)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
