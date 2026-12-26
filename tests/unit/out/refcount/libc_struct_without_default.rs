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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct UserDefined {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    pub a: Box<[i32]>,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl UserDefined {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<UserDefined>) {
        let _a0 = _a0.as_pointer();
        {
            (field_ptr!(this, a)).write((0..1).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (field_ptr!(this, a)).decay();
            for __i in 0..1 {
                Constructor::construct(
                    __p.offset(__i),
                    ((field_ref!(_a0, a).decay()).offset(__i).bind_rvalue(),),
                );
            }
        };
        Constructor::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        {
            (field_ptr!(this, a)).write((0..1).map(|_| ZeroInitialization::zero_init()).collect());
            Constructor::construct((field_ptr!(this, a)), ())
        };
        Constructor::construct((field_ptr!(this, v)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct FieldIsLibcType {
    #[offset(0)]
    #[byte_size(16)]
    pub addr: libcc2rs::Sockaddr,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<libcc2rs::Pollfd> = Rc::new(RefCell::new(Default::default()));
    (*p.borrow_mut()).fd = -1_i32;
    (*p.borrow_mut()).events = 0_i16;
    (*p.borrow_mut()).revents = 2_i16;
    assert!(({ (*p.borrow()).fd } == -1_i32));
    assert!((({ (*p.borrow()).events } as i32) == 0));
    assert!((({ (*p.borrow()).revents } as i32) == 2));
    let ia: Value<libcc2rs::InAddr> = Rc::new(RefCell::new(Default::default()));
    (*ia.borrow_mut()).s_addr = (1 as ::libc::in_addr_t);
    assert!(({ (*ia.borrow()).s_addr } == (1 as ::libc::in_addr_t)));
    let t: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    (*t.borrow_mut()).tm_year = 124;
    (*t.borrow_mut()).tm_mon = 5;
    (*t.borrow_mut()).tm_mday = 15;
    assert!(({ (*t.borrow()).tm_year } == 124));
    assert!(({ (*t.borrow()).tm_mon } == 5));
    assert!(({ (*t.borrow()).tm_mday } == 15));
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    (*st.borrow_mut()).st_size = (1024 as ::libc::off_t);
    assert!(({ (*st.borrow()).st_size } == (1024 as ::libc::off_t)));
    object!(ud, UserDefined::constructor_1());
    elem!(field_ref!(ud.as_pointer(), a).decay(), 0_usize).write(3);
    assert!(((elem!(field_ref!(ud.as_pointer(), a).decay(), 0_usize).read()) == 3));
    assert!((CxxVector::size((field_ptr!(ud.as_pointer(), v)).bind_lvalue_const()) == 0_usize));
    let mut filt: FieldIsLibcType = <FieldIsLibcType>::default();
    filt.addr.sa_family = 2_u16;
    assert!(((filt.addr.sa_family as i32) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
