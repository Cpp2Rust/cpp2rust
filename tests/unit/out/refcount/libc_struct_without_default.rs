extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CopyConstructible, CopyAssignable,
)]
#[byte_size(32)]
pub struct UserDefined {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    pub a: Box<[i32]>,
    #[offset(8)]
    #[byte_size(24)]
    pub v: Vec<i32>,
}
impl MoveConstructible for UserDefined {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<UserDefined>) {
        field!((*this), a).write({
            let __v: Value<Box<[i32]>> =
                Rc::new(RefCell::new((0..1).map(|_| <i32>::zero_init()).collect()));
            let __p: Ptr<i32> = __v.decay();
            for __i in 0..1 {
                MoveConstructible::move_constructor(
                    &__p.offset(__i),
                    field_ref!(_a0, a).decay().offset(__i),
                );
            }
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        field!((*this), v).write(field!(_a0, v).with_mut(std::mem::take));
    }
}
impl MoveAssignable for UserDefined {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<UserDefined>) -> Ptr<UserDefined> {
        {
            for __i in 0..1 {
                MoveAssignable::move_assign(
                    &field_ref!((*this), a).as_pointer().decay().offset(__i),
                    field_ref!(_a0, a).decay().offset(__i),
                );
            }
            field_ref!((*this), a).as_pointer()
        };
        field!((*this), v).with_mut(|__b0| {
            (*__b0) = field!(_a0, v).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
impl Default for UserDefined {
    fn default() -> Self {
        {
            UserDefined {
                a: Box::<[i32]>::from(std::array::from_fn::<_, 1, _>(|_| 0_i32)),
                v: Default::default(),
            }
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
)]
#[byte_size(16)]
pub struct FieldIsLibcType {
    #[offset(0)]
    #[byte_size(16)]
    pub addr: libcc2rs::Sockaddr,
}
impl Default for FieldIsLibcType {
    fn default() -> Self {
        {
            FieldIsLibcType {
                addr: Default::default(),
            }
        }
    }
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
    let ud: Value<UserDefined> = Rc::new(RefCell::new(<UserDefined>::default()));
    elem!(field_ref!(ud.as_pointer(), a).decay(), 0_usize).write(3);
    assert!(((elem!(field_ref!(ud.as_pointer(), a).decay(), 0_usize).read()) == 3));
    assert!(({ ((*ud.borrow()).v.len() == 0_usize) }));
    let mut filt: FieldIsLibcType = <FieldIsLibcType>::default();
    filt.addr.sa_family = 2_u16;
    assert!(((filt.addr.sa_family as i32) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
