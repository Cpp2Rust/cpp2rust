extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn bytes(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
    pub fn aligner(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct node {
    #[offset(0)]
    pub len: usize,
    #[offset(8)]
    pub pos: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub x: anon_0,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut tail_size: usize = 32_usize;
    let mut n: Ptr<node> =
        libcc2rs::malloc_refcount(((24usize as u64).wrapping_add((tail_size as u64)) as usize))
            .reinterpret_cast::<node>();
    field!(n, len).write(tail_size);
    {
        let i: Value<usize> = Rc::new(RefCell::new(0_usize));
        'loop_: while ((*i.borrow()) < tail_size) {
            'for_body: {
                elem!(anon_0::bytes(field_ptr!(n, x)), (*i.borrow()))
                    .write({ (((*i.borrow()) & 255_usize) as u8) });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    {
        let i: Value<usize> = Rc::new(RefCell::new(0_usize));
        'loop_: while ((*i.borrow()) < tail_size) {
            'for_body: {
                assert!(
                    ({
                        ({
                            ((elem!(anon_0::bytes(field_ptr!(n, x)), (*i.borrow())).read()) as i32)
                        } == { ((((*i.borrow()) & 255_usize) as u8) as i32) })
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let mut p: Ptr<u8> = (anon_0::bytes(field_ptr!(n, x)).offset((10) as isize));
    assert!((((p.read()) as i32) == 10));
    p.write(170_u8);
    assert!((((elem!(anon_0::bytes(field_ptr!(n, x)), 10).read()) as i32) == 170));
    field!(n, pos).write(20_usize);
    let mut q: Ptr<u8> = (anon_0::bytes(field_ptr!(n, x)).offset((n.with(|__s| __s.pos)) as isize));
    assert!((((q.read()) as i32) == 20));
    q.write(187_u8);
    assert!((((q.read()) as i32) == 187));
    libcc2rs::free_refcount((n).to_any());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
