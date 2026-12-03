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
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(32)]
pub struct NonCopy {
    #[offset(0)]
    #[byte_size(24)]
    pub data: Vec<i32>,
    #[offset(24)]
    pub tag: i32,
}
impl ConstructibleFrom<()> for NonCopy {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, data).write(Vec::new());
        field!(this, tag).write(0);
    }
}
impl Default for NonCopy {
    fn default() -> Self {
        {
            NonCopy {
                data: Default::default(),
                tag: 0,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[NonCopy]>> = Rc::new(RefCell::new(Box::new(
        std::array::from_fn::<_, 3, _>(|_| {
            let __v: Value<NonCopy> = Rc::new(RefCell::new(<NonCopy>::zero_init()));
            <NonCopy as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }),
    )));
    (*arr.borrow_mut())[(0) as usize].tag = 7;
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(42));
        MoveConstructible::push_moved(
            &field_ref!(arr.decay().offset(1), data).as_pointer(),
            __tmp_0.as_pointer(),
        )
    });
    assert!(({ (*arr.borrow())[(0) as usize].tag } == 7));
    assert!(({ ((*arr.borrow())[(1) as usize].data.len() == 1_usize) }));
    assert!(((vec_elem!(arr.decay().offset(1), data, 0_usize).read()) == 42));
    assert!(({ (*arr.borrow())[(2) as usize].tag } == 0));
    assert!(({ ((*arr.borrow())[(2) as usize].data.len() == 0_usize) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
